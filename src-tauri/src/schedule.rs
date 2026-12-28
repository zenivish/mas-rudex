use crate::{
    academics::{date, Semester},
    db::db_error,
};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use time::{macros::format_description, Duration, OffsetDateTime, Time};
use uuid::Uuid;

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Plan {
    pub id: Option<String>,
    pub course_id: String,
    pub room_id: Option<String>,
    pub kind: String,
    pub day: String,
    pub start: String,
    pub end: String,
    pub repeat_until: Option<String>,
}

#[derive(Serialize, Debug)]
pub struct Meeting {
    #[serde(flatten)]
    pub plan: Plan,
    pub slot_date: String,
    pub cancelled: bool,
    pub series: Option<String>,
    pub weekly: bool,
}

pub(crate) fn offset(semester: &Semester) -> i64 {
    match semester.time_zone.as_str() {
        "Asia/Makassar" => 8 * 3600,
        "Asia/Jayapura" => 9 * 3600,
        _ => 7 * 3600,
    }
}

fn local(timestamp: i64, semester: &Semester) -> rusqlite::Result<OffsetDateTime> {
    timestamp
        .checked_add(offset(semester))
        .and_then(|s| OffsetDateTime::from_unix_timestamp(s).ok())
        .ok_or(rusqlite::Error::InvalidQuery)
}

fn clock(dt: OffsetDateTime, separator: char) -> String {
    format!("{:02}{separator}{:02}", dt.hour(), dt.minute())
}

pub fn list(db: &Connection, semester: &Semester) -> Result<Vec<Meeting>, String> {
    let mut stmt = db
        .prepare(
            "SELECT m.id,course_id,room_id,kind,starts_at,ends_at,slot_date,
          m.state='cancelled',series_id IS NOT NULL,series_id
         FROM meetings m JOIN courses c ON c.id=m.course_id
         WHERE c.semester_id=?1 ORDER BY starts_at,ends_at",
        )
        .map_err(db_error)?;
    let rows = stmt
        .query_map([&semester.id], |row| {
            let start = local(row.get(4)?, semester)?;
            let end = local(row.get(5)?, semester)?;
            Ok(Meeting {
                plan: Plan {
                    id: row.get(0)?,
                    course_id: row.get(1)?,
                    room_id: row.get(2)?,
                    kind: row.get(3)?,
                    day: start.date().to_string(),
                    start: clock(start, ':'),
                    end: clock(end, ':'),
                    repeat_until: None,
                },
                slot_date: row.get(6)?,
                cancelled: row.get(7)?,
                weekly: row.get(8)?,
                series: row.get(9)?,
            })
        })
        .map_err(db_error)?;
    rows.collect::<Result<_, _>>().map_err(db_error)
}

fn time(input: &str) -> Result<Time, String> {
    Time::parse(input, format_description!("[hour]:[minute]"))
        .map_err(|_| "Gunakan jam dan menit yang valid.".into())
}

pub fn overlaps(start: i64, end: i64, other_start: i64, other_end: i64) -> bool {
    start < other_end && other_start < end
}

pub fn save(
    db: &Connection,
    semester: &Semester,
    plan: Plan,
    confirmed: bool,
    skip_existing: bool,
) -> Result<(Vec<String>, usize), String> {
    let first = date(&plan.day)?;
    let last = match &plan.repeat_until {
        Some(until) if plan.id.is_none() => date(until)?,
        Some(_) => return Err("Edit satu pertemuan saja.".into()),
        None => first,
    };
    if first < date(&semester.starts_on)? || last > date(&semester.ends_on)? || last < first {
        return Err("Pilih tanggal di dalam semester dan periksa akhir pengulangan.".into());
    }
    let start = time(&plan.start)?;
    let end = time(&plan.end)?;
    if end <= start {
        return Err("Jam selesai harus setelah jam mulai.".into());
    }
    let valid: bool = db
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM courses WHERE id=?1 AND semester_id=?2)
         AND (?3 IS NULL OR EXISTS(SELECT 1 FROM rooms WHERE id=?3))
         AND (?4 IS NULL OR EXISTS(SELECT 1 FROM meetings WHERE id=?4 AND course_id=?1))",
            params![plan.course_id, semester.id, plan.room_id, plan.id],
            |r| r.get(0),
        )
        .map_err(db_error)?;
    if !valid
        || !matches!(
            plan.kind.as_str(),
            "lecture" | "lab" | "midterm" | "final" | "makeup"
        )
    {
        return Err("Periksa mata kuliah, ruangan, dan jenis pertemuan.".into());
    }

    let weeks = (last - first).whole_days() / 7;
    if weeks > 52 {
        return Err("Buat seri untuk maksimal 53 pertemuan sekaligus.".into());
    }
    let mut dates = Vec::new();
    for week in 0..=weeks {
        let day = first + Duration::weeks(week);
        if plan.repeat_until.is_some() && db.query_row("SELECT EXISTS(SELECT 1 FROM academic_events WHERE semester_id=?1 AND holiday=1 AND ?2 BETWEEN starts_on AND ends_on)",params![semester.id,day.to_string()],|r|r.get::<_,bool>(0)).map_err(db_error)?{
            continue;
        }
        let utc = |t| day.with_time(t).assume_utc().unix_timestamp() - offset(semester);
        if skip_existing && db.query_row(
            "SELECT EXISTS(SELECT 1 FROM meetings WHERE course_id=?1 AND starts_at=?2 AND ends_at=?3 AND room_id IS ?4 AND kind=?5)",
            params![plan.course_id,utc(start),utc(end),plan.room_id,plan.kind],|row|row.get::<_,bool>(0)).map_err(db_error)?{
            continue;
        }
        dates.push((day, utc(start), utc(end)));
    }
    let count = dates.len();
    if count == 0 {
        return Ok((vec![], 0));
    }
    if !confirmed {
        let mut stmt = db.prepare(
            "SELECT c.name,m.starts_at,m.ends_at FROM meetings m JOIN courses c ON m.course_id=c.id
             WHERE c.semester_id=?1 AND m.state='scheduled' AND m.id IS NOT ?2
             AND m.ends_at>?3 AND m.starts_at<?4 ORDER BY m.starts_at"
        ).map_err(db_error)?;
        let mut conflicts = Vec::new();
        let mut rows = stmt
            .query(params![
                semester.id,
                plan.id,
                dates[0].1,
                dates[count - 1].2
            ])
            .map_err(db_error)?;
        while let Some(row) = rows.next().map_err(db_error)? {
            let a: i64 = row.get(1).map_err(db_error)?;
            let b: i64 = row.get(2).map_err(db_error)?;
            for (day, from, to) in &dates {
                if overlaps(*from, *to, a, b) {
                    let name: String = row.get(0).map_err(db_error)?;
                    conflicts.push(format!(
                        "{} · {} ({}–{})",
                        format_args!(
                            "{:02}/{:02}/{:04}",
                            day.day(),
                            day.month() as u8,
                            day.year()
                        ),
                        name,
                        clock(local(a, semester).map_err(db_error)?, '.'),
                        clock(local(b, semester).map_err(db_error)?, '.')
                    ));
                }
            }
        }
        if !conflicts.is_empty() {
            return Ok((conflicts, 0));
        }
    }

    let series = plan.repeat_until.map(|_| Uuid::new_v4().to_string());
    for (day, from, to) in dates {
        if let Some(id) = &plan.id {
            db.execute(
                "UPDATE meetings SET room_id=?1,kind=?2,starts_at=?3,ends_at=?4,
              state='scheduled',updated_at=unixepoch() WHERE id=?5",
                params![plan.room_id, plan.kind, from, to, id],
            )
            .map_err(db_error)?;
        } else {
            db.execute("INSERT INTO meetings
               (id,course_id,room_id,kind,series_id,slot_date,starts_at,ends_at,state,created_at,updated_at)
               VALUES (?1,?2,?3,?4,?5,?6,?7,?8,'scheduled',unixepoch(),unixepoch())",
               params![Uuid::new_v4().to_string(),plan.course_id,plan.room_id,plan.kind,series,day.to_string(),from,to]
            ).map_err(db_error)?;
        }
    }
    Ok((Vec::new(), count))
}
