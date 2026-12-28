use crate::db::db_error;
use rusqlite::{params, Connection, TransactionBehavior};
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

pub fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64
}

pub fn fire_at(target: i64, lead_min: i64) -> i64 {
    target - lead_min * 60
}

#[derive(Deserialize, Serialize, Debug)]
pub struct Options {
    pub class_min: Option<i64>,
    pub task_min: Option<i64>,
    pub second_min: Option<i64>,
}

pub fn options(db: &mut Connection, change: Option<Options>) -> Result<Options, String> {
    if let Some(o) = change {
        if [o.class_min, o.task_min, o.second_min]
            .into_iter()
            .flatten()
            .any(|n| !(0..=525600).contains(&n))
        {
            return Err("Pilih jarak 0 sampai 525600 menit.".into());
        }
        if o.task_min.is_some() && o.task_min == o.second_min {
            return Err("Pilih dua waktu yang berbeda atau matikan salah satunya.".into());
        }
        let tx = db
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(db_error)?;
        tx.execute(
            "UPDATE reminder_options SET class_min=?1,task_min=?2,second_min=?3",
            params![o.class_min, o.task_min, o.second_min],
        )
        .map_err(db_error)?;
        sync(&tx, now())?;
        tx.commit().map_err(db_error)?;
        return Ok(o);
    }
    db.query_row(
        "SELECT class_min,task_min,second_min FROM reminder_options",
        [],
        |r| {
            Ok(Options {
                class_min: r.get(0)?,
                task_min: r.get(1)?,
                second_min: r.get(2)?,
            })
        },
    )
    .map_err(db_error)
}

// Selalu dipanggil dalam transaksi perubahan jadwal, tugas, semester, atau pengaturan.
pub fn sync(db: &Connection, current: i64) -> Result<(), String> {
    db.execute(
        "UPDATE reminders SET state='cancelled',updated_at=?1 WHERE state='pending'
        AND (coalesce(task_id,meeting_id), task_id IS NULL, lead_min) NOT IN
        (SELECT coalesce(task_id,meeting_id), task_id IS NULL, lead_min FROM reminder_targets)",
        [current],
    )
    .map_err(db_error)?;
    let mut query = db
        .prepare(
            "SELECT t.task_id,t.meeting_id,t.target,t.lead_min
        FROM reminder_targets t LEFT JOIN reminders r ON r.lead_min=t.lead_min AND
        (r.task_id=t.task_id OR r.meeting_id=t.meeting_id)
        WHERE r.id IS NULL OR r.state='cancelled' OR r.fire_at<>t.target-60*t.lead_min",
        )
        .map_err(db_error)?;
    let targets = query
        .query_map([], |r| {
            Ok((
                r.get::<_, Option<String>>(0)?,
                r.get::<_, Option<String>>(1)?,
                r.get::<_, i64>(2)?,
                r.get::<_, i64>(3)?,
            ))
        })
        .map_err(db_error)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(db_error)?;
    let mut upsert=db.prepare("INSERT INTO reminders(id,task_id,meeting_id,lead_min,fire_at,state,created_at,updated_at)
        VALUES(?1,?2,?3,?4,?5,?6,?7,?7)
        ON CONFLICT DO UPDATE SET fire_at=excluded.fire_at,state=excluded.state,updated_at=excluded.updated_at").map_err(db_error)?;
    for (task, meeting, target, lead) in targets {
        let fire = fire_at(target, lead);
        let state = if fire > current { "pending" } else { "skipped" };
        upsert
            .execute(params![
                Uuid::new_v4().to_string(),
                task,
                meeting,
                lead,
                fire,
                state,
                current
            ])
            .map_err(db_error)?;
    }
    Ok(())
}

#[derive(Serialize, Debug, Default)]
pub struct Batch {
    pub missed: usize,
    pub alerts: Vec<String>,
}

// Waktu disuntikkan supaya tes tidak perlu menunggu deadline sungguhan.
pub fn tick(
    db: &mut Connection,
    current: i64,
    starting: bool,
) -> Result<(Batch, Option<i64>), String> {
    let mut batch = Batch::default();
    let next = |db: &Connection| {
        db.query_row(
            "SELECT min(fire_at) FROM reminders WHERE state='pending'",
            [],
            |r| r.get::<_, Option<i64>>(0),
        )
        .map_err(db_error)
    };
    let first = next(db)?;
    if first.is_none_or(|at| at > current) {
        return Ok((batch, first));
    }
    let tx = db
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(db_error)?;
    let cutoff = if starting { current } else { current - 60 };
    batch.missed=tx.execute("UPDATE reminders SET state='skipped',updated_at=?1 WHERE state='pending' AND fire_at<?2",
        params![current,cutoff]).map_err(db_error)?;
    {
        let alerts = events(&tx, cutoff, current)?;
        for (id, _, text) in alerts {
            tx.execute(
                "UPDATE reminders SET state='sent',updated_at=?2 WHERE id=?1",
                params![id, current],
            )
            .map_err(db_error)?;
            batch.alerts.push(text);
        }
    }
    tx.execute("UPDATE reminders SET state='cancelled',updated_at=?1 WHERE state='pending' AND fire_at<=?1",[current]).map_err(db_error)?;
    let future = next(&tx)?;
    tx.commit().map_err(db_error)?;
    Ok((batch, future))
}

fn events(db: &Connection, start: i64, end: i64) -> Result<Vec<(String, i64, String)>, String> {
    let mut stmt=db.prepare("SELECT r.id,t.title,c.name,rm.name,rm.building,
            strftime('%d/%m %H:%M',coalesce(t.due_at,m.starts_at),'unixepoch',
             CASE s.time_zone WHEN 'Asia/Makassar' THEN '+8 hours' WHEN 'Asia/Jayapura' THEN '+9 hours' ELSE '+7 hours' END),
            CASE s.time_zone WHEN 'Asia/Makassar' THEN 'WITA' WHEN 'Asia/Jayapura' THEN 'WIT' ELSE 'WIB' END, r.fire_at
            FROM reminders r LEFT JOIN tasks t ON r.task_id=t.id LEFT JOIN meetings m ON r.meeting_id=m.id
            LEFT JOIN rooms rm ON rm.id=m.room_id JOIN courses c ON c.id=coalesce(t.course_id,m.course_id)
            JOIN semesters s ON c.semester_id=s.id WHERE r.state='pending' AND r.fire_at BETWEEN ?1 AND ?2 AND s.state='active'
            AND ((t.status NOT IN ('draft','submitted') AND t.due_at=r.fire_at+60*r.lead_min)
             OR (m.state='scheduled' AND m.starts_at=r.fire_at+60*r.lead_min)) ORDER BY r.fire_at,r.id").map_err(db_error)?;
    let alerts = stmt
        .query_map([start, end], |row| {
            let name: String = row.get(2)?;
            let what = if let Some(title) = row.get::<_, Option<String>>(1)? {
                format!("Tenggat {title} · {name}")
            } else {
                let room: Option<String> = row.get(3)?;
                let building: Option<String> = row.get(4)?;
                [Some(name), room, building]
                    .into_iter()
                    .flatten()
                    .collect::<Vec<_>>()
                    .join(" · ")
            };
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, i64>(7)?,
                format!(
                    "{what} · {} {}",
                    row.get::<_, String>(5)?,
                    row.get::<_, String>(6)?
                ),
            ))
        })
        .map_err(db_error)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(db_error)?;
    Ok(alerts)
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Alarm {
    pub at: i64,
    pub text: String,
}

// Satu waktu cukup satu notifikasi, meski beberapa tugas jatuh tempo bersamaan.
pub fn schedule(db: &Connection, now: i64) -> Result<Vec<Alarm>, String> {
    let events = events(db, now.saturating_add(1), i64::MAX)?;
    Ok(events
        .chunk_by(|a, b| a.1 == b.1)
        .map(|group| Alarm {
            at: group[0].1,
            text: if group.len() == 1 {
                group[0]
                    .2
                    .chars()
                    .filter(|c| !c.is_control())
                    .take(240)
                    .collect()
            } else {
                format!(
                    "{} pengingat bersamaan. Buka Mas Rudex untuk melihat semuanya.",
                    group.len()
                )
            },
        })
        .collect())
}
