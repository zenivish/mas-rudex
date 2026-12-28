use crate::{
    db::{self, clean, db_error},
    schedule,
};
use rusqlite::{params, Connection, TransactionBehavior};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Item {
    pub id: Option<String>,
    pub label: String,
    pub is_done: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Task {
    pub id: Option<String>,
    pub title: String,
    pub course_id: Option<String>,
    pub due_at: Option<i64>,
    pub estimate_minutes: Option<i64>,
    pub requirements: Option<String>,
    pub description: Option<String>,
    pub work_type: Option<String>,
    pub submission_url: Option<String>,
    pub priority: String,
    pub status: String,
    #[serde(skip_deserializing)]
    pub submitted_at: Option<i64>,
    pub checklist: Vec<Item>,
}

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum Change {
    Save {
        data: Box<Task>,
    },
    Delete {
        id: String,
    },
    SetSubmitted {
        id: String,
        submitted: bool,
    },
    SetStep {
        id: String,
        step: String,
        done: bool,
    },
}

#[derive(Serialize, Debug)]
pub struct TaskSummary {
    pub id: String,
    pub title: String,
    pub course_id: Option<String>,
    pub due_at: Option<i64>,
    pub estimate_minutes: Option<i64>,
    pub priority: String,
    pub status: String,
    pub remaining_minutes: Option<i64>,
    pub slack_minutes: Option<i64>,
    pub steps: u32,
    pub done: u32,
}

#[derive(Serialize, Debug)]
pub struct Board {
    pub courses: Vec<(String, String)>,
    pub offset_seconds: i64,
    pub tasks: Vec<TaskSummary>,
    pub priority_order: Vec<String>,
}

pub(crate) fn save(
    db: &Connection,
    task: Task,
    courses: &[(String, String)],
) -> Result<(), String> {
    let title = task.title.trim();
    if title.is_empty() || title.chars().count() > 200 || title.chars().any(char::is_control) {
        return Err("Isi judul tugas dengan 1 sampai 200 karakter.".into());
    }
    match &task.course_id {
        None if task.status != "draft" || task.due_at.is_some() => {
            return Err("Pilih mata kuliah atau simpan draf tanpa tenggat.".into())
        }
        Some(id) if !courses.iter().any(|(key, _)| key == id) => {
            return Err("Pilih mata kuliah dari semester aktif.".into())
        }
        _ => {}
    }
    if let Some(due) = task.due_at {
        let year = time::OffsetDateTime::from_unix_timestamp(due)
            .ok()
            .map(|time| time.year());
        if !matches!(year, Some(1..=9999)) || due % 60 != 0 {
            return Err("Periksa tanggal dan jam tenggat.".into());
        }
    }
    if task
        .estimate_minutes
        .is_some_and(|v| !(1..=60000).contains(&v))
    {
        return Err("Isi estimasi antara 1 dan 60.000 menit.".into());
    }
    let url = clean(task.submission_url);
    if let Some(link) = &url {
        let host = link
            .strip_prefix("https://")
            .or_else(|| link.strip_prefix("http://"));
        if host.is_none_or(|s| s.is_empty() || s.starts_with(['/', '?', '#']))
            || link.contains(char::is_whitespace)
        {
            return Err("Gunakan tautan lengkap yang diawali https:// atau http://.".into());
        }
    }
    let id = task.id.unwrap_or_else(|| Uuid::new_v4().to_string());
    db.execute("INSERT INTO tasks(id,title,course_id,due_at,requirements,description,work_type,submission_url,
        priority,status,estimate_minutes,submitted_at,created_at,updated_at)
        VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,CASE WHEN ?10='submitted' THEN unixepoch() END,unixepoch(),unixepoch())
        ON CONFLICT(id) DO UPDATE SET title=excluded.title,course_id=excluded.course_id,due_at=excluded.due_at,
        requirements=excluded.requirements,description=excluded.description,work_type=excluded.work_type,
        submission_url=excluded.submission_url,priority=excluded.priority,status=excluded.status,estimate_minutes=excluded.estimate_minutes,
        submitted_at=CASE WHEN excluded.status='submitted' THEN coalesce(tasks.submitted_at,unixepoch()) END,
        updated_at=unixepoch()",
        params![id,title,task.course_id,task.due_at,clean(task.requirements),clean(task.description),task.work_type,url,
                task.priority,task.status,task.estimate_minutes]).map_err(db_error)?;

    // Geser posisi lama dulu agar nomor urut tetap unik ketika sebuah langkah dihapus.
    let count = task.checklist.len() as i64;
    db.execute("UPDATE checklist_items SET position=position+?1+
        (SELECT coalesce(max(position)+1,0) FROM checklist_items WHERE task_id=?2) WHERE task_id=?2",
        params![count,id]).map_err(db_error)?;
    for (position, item) in task.checklist.into_iter().enumerate() {
        let position = position as i64;
        let label = item.label.trim();
        if label.is_empty() || label.chars().count() > 200 {
            return Err("Isi tiap langkah dengan 1 sampai 200 karakter.".into());
        }
        let changed = if let Some(key) = item.id {
            db.execute("UPDATE checklist_items SET label=?1,position=?2,is_done=?3,updated_at=unixepoch()
                WHERE id=?4 AND task_id=?5 AND position>=?6",params![label,position,item.is_done,key,id,count])
        } else {
            db.execute("INSERT INTO checklist_items(id,task_id,label,position,is_done,created_at,updated_at)
                VALUES(?1,?2,?3,?4,?5,unixepoch(),unixepoch())",params![Uuid::new_v4().to_string(),id,label,position,item.is_done])
        }.map_err(db_error)?;
        if changed != 1 {
            return Err("Langkah tugas sudah berubah. Buka ulang daftar tugas.".into());
        }
    }
    db.execute(
        "DELETE FROM checklist_items WHERE task_id=?1 AND position>=?2",
        params![id, count],
    )
    .map_err(db_error)?;
    Ok(())
}

pub(crate) fn summaries(
    db: &Connection,
    semester_id: Option<&str>,
) -> Result<Vec<TaskSummary>, String> {
    // Hitung progres di SQLite. Isi tiap langkah hanya diperlukan di formulir detail.
    let mut stmt = db
        .prepare(
            "SELECT t.id,t.title,t.course_id,t.due_at,t.priority,t.status,
                count(i.task_id),coalesce(sum(i.is_done),0),t.estimate_minutes
            FROM tasks t LEFT JOIN courses c ON c.id=t.course_id
            LEFT JOIN checklist_items i ON i.task_id=t.id
            WHERE t.course_id IS NULL OR c.semester_id=?1
            GROUP BY t.id
            ORDER BY t.status='submitted',t.due_at IS NULL,t.due_at,t.updated_at DESC,t.id",
        )
        .map_err(db_error)?;
    let rows = stmt
        .query_map([semester_id], |row| {
            Ok(TaskSummary {
                id: row.get(0)?,
                title: row.get(1)?,
                course_id: row.get(2)?,
                due_at: row.get(3)?,
                priority: row.get(4)?,
                status: row.get(5)?,
                steps: row.get(6)?,
                done: row.get(7)?,
                estimate_minutes: row.get(8)?,
                remaining_minutes: None,
                slack_minutes: None,
            })
        })
        .map_err(db_error)?;
    rows.collect::<Result<Vec<_>, _>>().map_err(db_error)
}

pub fn detail(db: &mut Connection, semester_id: Option<&str>, id: &str) -> Result<Task, String> {
    let tx = db.transaction().map_err(db_error)?;
    let mut task = tx
        .query_row(
            "SELECT t.title,t.course_id,t.due_at,t.requirements,t.description,t.work_type,
            t.submission_url,t.priority,t.status,t.submitted_at,t.estimate_minutes
        FROM tasks t LEFT JOIN courses c ON c.id=t.course_id
        WHERE t.id=?1 AND (t.course_id IS NULL OR (c.semester_id=?2 AND c.semester_id IN
            (SELECT id FROM semesters WHERE state='active')))",
            params![id, semester_id],
            |row| {
                Ok(Task {
                    id: Some(id.to_owned()),
                    title: row.get(0)?,
                    course_id: row.get(1)?,
                    due_at: row.get(2)?,
                    requirements: row.get(3)?,
                    description: row.get(4)?,
                    work_type: row.get(5)?,
                    submission_url: row.get(6)?,
                    priority: row.get(7)?,
                    status: row.get(8)?,
                    submitted_at: row.get(9)?,
                    estimate_minutes: row.get(10)?,
                    checklist: Vec::new(),
                })
            },
        )
        .map_err(|e| match e {
            rusqlite::Error::QueryReturnedNoRows => {
                "Tugas tidak tersedia di semester aktif.".to_owned()
            }
            _ => db_error(e),
        })?;
    task.checklist = tx
        .prepare("SELECT id,label,is_done FROM checklist_items WHERE task_id=?1 ORDER BY position")
        .map_err(db_error)?
        .query_map([id], |r| {
            Ok(Item {
                id: r.get(0)?,
                label: r.get(1)?,
                is_done: r.get(2)?,
            })
        })
        .map_err(db_error)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(db_error)?;
    tx.commit().map_err(db_error)?;
    Ok(task)
}

/// Hitung sisa waktu sampai tenggat. Kelas yang bentrok hanya dihitung sekali.
fn prioritize(
    db: &Connection,
    semester_id: Option<&str>,
    tasks: &mut [TaskSummary],
    now: i64,
) -> Result<(), String> {
    let mut stmt = db
        .prepare(
            "SELECT m.starts_at,m.ends_at FROM meetings m
        JOIN courses c ON m.course_id=c.id WHERE c.semester_id=?1
        AND m.state='scheduled' AND m.ends_at>?2 ORDER BY m.starts_at",
        )
        .map_err(db_error)?;
    let rows = stmt
        .query_map(params![semester_id, now], |r| {
            Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?))
        })
        .map_err(db_error)?;
    let mut classes = Vec::new();
    let (mut end, mut total) = (now, 0i64);
    for row in rows {
        let (start, stop) = row.map_err(db_error)?;
        let start = start.max(end);
        if stop > start {
            classes.push((start, stop, total));
            total += stop - start;
            end = stop;
        }
    }
    for task in tasks {
        task.remaining_minutes = task.estimate_minutes.map(|minutes| {
            if task.steps == 0 {
                minutes
            } else {
                (minutes * (task.steps - task.done) as i64 + task.steps as i64 - 1)
                    / task.steps as i64
            }
        });
        if matches!(task.status.as_str(), "submitted" | "draft") {
            continue;
        }
        let Some(due) = task.due_at else { continue };
        let index = classes.partition_point(|&(start, _, _)| start < due);
        let busy = classes[..index]
            .last()
            .map_or(0, |&(start, stop, before)| before + stop.min(due) - start);
        task.slack_minutes =
            Some((due - now - busy).div_euclid(60) - task.remaining_minutes.unwrap_or_default());
    }
    Ok(())
}

impl TaskSummary {
    fn rank(&self, now: i64) -> (bool, i64, Option<i64>) {
        let bonus = match self.priority.as_str() {
            "high" => 360,
            "low" => -180,
            _ => 0,
        };
        let slack = self
            .slack_minutes
            .unwrap_or(7 * 1440 - self.remaining_minutes.unwrap_or_default());
        (
            self.due_at.is_none_or(|due| due >= now),
            slack - bonus,
            self.due_at,
        )
    }
}

pub fn board(
    db: &mut Connection,
    semester_id: Option<&str>,
    change: Option<Change>,
) -> Result<Board, String> {
    let tx = db
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(db_error)?;
    let active = db::list(&tx)?.into_iter().find(|s| s.state == "active");
    if active.as_ref().map(|s| s.id.as_str()) != semester_id {
        return Err("Semester aktif berubah. Buka ulang aplikasi.".into());
    }
    let courses = tx
        .prepare(
            "SELECT id,name || coalesce(' · ' || section,'') FROM courses
        WHERE semester_id=?1 ORDER BY name COLLATE NOCASE,section",
        )
        .map_err(db_error)?
        .query_map([semester_id], |r| Ok((r.get(0)?, r.get(1)?)))
        .map_err(db_error)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(db_error)?;
    if let Some(change) = change {
        let key = match &change {
            Change::Save { data } => data.id.as_ref(),
            Change::Delete { id }
            | Change::SetSubmitted { id, .. }
            | Change::SetStep { id, .. } => Some(id),
        };
        if let Some(id) = key {
            let visible: bool = tx
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM tasks t LEFT JOIN courses c ON t.course_id=c.id
                WHERE t.id=?1 AND (t.course_id IS NULL OR c.semester_id=?2))",
                    params![id, semester_id],
                    |r| r.get(0),
                )
                .map_err(db_error)?;
            if !visible {
                return Err("Tugas tidak ditemukan. Buka ulang daftar tugas.".into());
            }
        }
        match change {
            Change::Save { data } => {
                let affects_reminders = data.id.is_some()
                    || (data.due_at.is_some()
                        && data.status != "draft"
                        && data.status != "submitted");
                save(&tx, *data, &courses)?;
                if affects_reminders {
                    crate::reminders::sync(&tx, crate::reminders::now())?;
                }
            }
            Change::SetSubmitted { id, submitted } => {
                let changed = tx
                    .execute(
                        "UPDATE tasks SET status=CASE WHEN ?1 THEN 'submitted' ELSE 'todo' END,
                       submitted_at=CASE WHEN ?1 THEN unixepoch() END, updated_at=unixepoch()
                     WHERE id=?2 AND status!='draft' AND (status='submitted')<>?1",
                        params![submitted, id],
                    )
                    .map_err(db_error)?;
                if changed == 0 {
                    return Err("Periksa status tugas sebelum menandainya lagi.".into());
                }
                crate::reminders::sync(&tx, crate::reminders::now())?;
            }
            Change::SetStep { id, step, done } => {
                let changed = tx.execute(
                    "UPDATE checklist_items SET is_done=?1,updated_at=unixepoch() WHERE id=?2 AND task_id=?3",
                    params![done, step, id],
                ).map_err(db_error)?;
                if changed == 0 {
                    return Err("Langkah tidak ditemukan dalam tugas ini.".into());
                }
                tx.execute("UPDATE tasks SET updated_at=unixepoch() WHERE id=?1", [id])
                    .map_err(db_error)?;
            }
            Change::Delete { id } => {
                #[cfg(windows)]
                crate::bin_data::archive(&tx, &id)?;
                tx.execute("DELETE FROM tasks WHERE id=?1", [id])
                    .map_err(db_error)?;
            }
        }
    }
    let mut tasks = summaries(&tx, semester_id)?;
    let now = crate::reminders::now();
    prioritize(&tx, semester_id, &mut tasks, now)?;
    let mut active_tasks: Vec<_> = tasks
        .iter()
        .filter(|t| !matches!(t.status.as_str(), "submitted" | "draft"))
        .collect();
    active_tasks.sort_by_key(|t| t.rank(now));
    let priority_order = active_tasks.into_iter().map(|t| t.id.clone()).collect();
    tx.commit().map_err(db_error)?;
    Ok(Board {
        courses,
        tasks,
        priority_order,
        offset_seconds: active.as_ref().map(schedule::offset).unwrap_or_default(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn priority_skips_cancelled_and_merges_overlaps() {
        let mut db = db::open(std::path::Path::new(":memory:")).unwrap();
        db.execute_batch("INSERT INTO semesters VALUES ('s','Genap','2027-03-01','2027-06-30','Asia/Makassar','active',0,0);
          INSERT INTO courses VALUES ('c','s','Struktur Data',NULL,'2A',3,0,0);
          INSERT INTO meetings VALUES ('a','c',NULL,'lecture',NULL,'2027-03-01',60,600,'scheduled',0,0),
            ('b','c',NULL,'lecture',NULL,'2027-03-01',300,900,'scheduled',0,0),
            ('d','c',NULL,'lecture',NULL,'2027-03-01',900,1500,'cancelled',0,0);
          INSERT INTO tasks(id,title,course_id,status,due_at,estimate_minutes,created_at,updated_at) VALUES
            ('a','Lap','c','doing',1800,21,0,0),('b','Kuis','c','todo',2400,NULL,0,0);
          INSERT INTO checklist_items VALUES ('x','a','A',0,1,0,0),('y','a','B',1,0,0,0);").unwrap();
        let mut list = summaries(&db, Some("s")).unwrap();
        prioritize(&db, Some("s"), &mut list, 0).unwrap();
        assert_eq!(list[0].remaining_minutes, Some(11));
        assert_eq!(list[0].slack_minutes, Some(5));
        assert_eq!(list[1].slack_minutes, Some(26));
        assert!(list[0].rank(0) < list[1].rank(0));
        list[1].priority = "high".into();
        assert!(list[0].rank(0) > list[1].rank(0));
        assert!(list[0].rank(1900) < list[1].rank(1900));
        let mut task = detail(&mut db, Some("s"), "a").unwrap();
        assert_eq!(task.estimate_minutes, Some(21));
        task.estimate_minutes = Some(0);
        assert!(save(&db, task, &[("c".into(), "Kelas".into())]).is_err());
    }

    #[test]
    fn quick_actions_respect_task_and_semester() {
        let mut db = db::open(std::path::Path::new(":memory:")).unwrap();
        db.execute_batch("INSERT INTO semesters VALUES ('s','Genap','2027-03-01','2027-06-30','Asia/Makassar','active',0,0);
            INSERT INTO courses VALUES ('c','s','Struktur Data',NULL,'2A',3,0,0);
            INSERT INTO tasks(id,title,course_id,status,due_at,created_at,updated_at) VALUES ('t','Laporan','c','doing',4070908800,0,0);
            INSERT INTO checklist_items(id,task_id,label,position,is_done,created_at,updated_at) VALUES ('i','t','Periksa',0,0,0,0);").unwrap();
        let submit = |submitted| {
            Some(Change::SetSubmitted {
                id: "t".into(),
                submitted,
            })
        };
        let step = |key: &str| {
            Some(Change::SetStep {
                id: "t".into(),
                step: key.into(),
                done: true,
            })
        };
        let semester = Some("s");
        assert!(board(&mut db, None, submit(true)).is_err());
        assert!(board(&mut db, semester, step("lain")).is_err());
        assert_eq!(
            board(&mut db, semester, step("i")).unwrap().tasks[0].done,
            1
        );
        board(&mut db, semester, submit(true)).unwrap();
        assert!(board(&mut db, semester, submit(true)).is_err());
        let done = detail(&mut db, semester, "t").unwrap();
        assert!(done.submitted_at.is_some() && done.checklist[0].is_done);
        board(&mut db, semester, submit(false)).unwrap();
        let reopened = detail(&mut db, semester, "t").unwrap();
        assert_eq!(reopened.status, "todo");
        assert!(reopened.submitted_at.is_none());
        db.execute("UPDATE tasks SET status='draft'", []).unwrap();
        assert!(board(&mut db, semester, submit(true)).is_err());
    }
}
