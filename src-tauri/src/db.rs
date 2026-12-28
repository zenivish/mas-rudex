use crate::academics::{Course, Lecturer, Room, Semester, SemesterInput};
use crate::schedule::{self, Meeting, Plan};
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use serde::{Deserialize, Serialize};
use std::path::Path;
use uuid::Uuid;

const MIGRATIONS: &[&str] = &[
    include_str!("../migrations/001_academics.sql"),
    include_str!("../migrations/002_meetings.sql"),
    include_str!("../migrations/003_tasks.sql"),
    include_str!("../migrations/004_reminders.sql"),
    include_str!("../migrations/005_study.sql"),
    include_str!("../migrations/006_reports.sql"),
    include_str!("../migrations/007_estimates.sql"),
    include_str!("../migrations/008_calendar.sql"),
];

pub(crate) fn db_error(err: rusqlite::Error) -> String {
    eprintln!("SQLite: {err}");
    "Gagal mengakses data lokal. Periksa ruang penyimpanan lalu coba lagi.".into()
}

pub fn open(path: &Path) -> Result<Connection, String> {
    prepare(Connection::open(path).map_err(db_error)?)
}

pub(crate) fn prepare(mut db: Connection) -> Result<Connection, String> {
    db.pragma_update(None, "foreign_keys", true)
        .map_err(db_error)?;
    // Hindari kunci tulis saat skema sudah sesuai. migrate memeriksa ulang di dalam transaksi.
    let version: u32 = db
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .map_err(db_error)?;
    if version as usize != MIGRATIONS.len() {
        migrate(&mut db, MIGRATIONS)?;
    }
    Ok(db)
}

fn migrate(db: &mut Connection, scripts: &[&str]) -> Result<(), String> {
    let tx = db
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(db_error)?;
    let version: u32 = tx
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .map_err(db_error)?;
    if version as usize > scripts.len() {
        return Err("Data ini berasal dari versi yang lebih baru. Perbarui Mas Rudex.".into());
    }
    for (index, script) in scripts.iter().enumerate().skip(version as usize) {
        tx.execute_batch(script).map_err(db_error)?;
        tx.pragma_update(None, "user_version", (index + 1) as i64)
            .map_err(db_error)?;
    }
    if version < 4 && scripts.len() >= 4 {
        crate::reminders::sync(&tx, crate::reminders::now())?;
    }
    tx.commit().map_err(db_error)
}

pub fn list(db: &Connection) -> Result<Vec<Semester>, String> {
    let mut statement = db
        .prepare(
            "SELECT id,label,starts_on,ends_on,time_zone,state FROM semesters
         ORDER BY state='active' DESC, starts_on DESC, label",
        )
        .map_err(db_error)?;
    let rows = statement
        .query_map([], |row| {
            Ok(Semester {
                id: row.get(0)?,
                label: row.get(1)?,
                starts_on: row.get(2)?,
                ends_on: row.get(3)?,
                time_zone: row.get(4)?,
                state: row.get(5)?,
            })
        })
        .map_err(db_error)?;
    rows.collect::<Result<Vec<_>, _>>().map_err(db_error)
}

pub fn save(
    db: &mut Connection,
    id: Option<String>,
    data: SemesterInput,
) -> Result<Vec<Semester>, String> {
    let tx = db
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(db_error)?;
    write_semester(&tx, id, data)?;
    let rows = list(&tx)?;
    tx.commit().map_err(db_error)?;
    Ok(rows)
}

pub(crate) fn write_semester(
    tx: &Connection,
    id: Option<String>,
    data: SemesterInput,
) -> Result<String, String> {
    data.validate()?;
    if let Some(key) = &id {
        let has_deadlines: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM semesters s JOIN courses c ON s.id=c.semester_id
             JOIN tasks t ON t.course_id=c.id WHERE s.id=?1 AND s.time_zone<>?2 AND t.due_at IS NOT NULL)",
            params![key,data.time_zone], |row| row.get(0)
        ).map_err(db_error)?;
        if has_deadlines {
            return Err(
                "Zona waktu terkunci karena ada tugas dengan tenggat di semester ini.".into(),
            );
        }
        let locked: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM semesters s JOIN courses c ON s.id=c.semester_id
              JOIN meetings m ON m.course_id=c.id WHERE s.id=?1 AND
              (s.time_zone<>?2 OR m.slot_date NOT BETWEEN ?3 AND ?4 OR
               date(m.starts_at,'unixepoch',CASE s.time_zone WHEN 'Asia/Jakarta' THEN '+7 hours'
                   WHEN 'Asia/Makassar' THEN '+8 hours' ELSE '+9 hours' END) NOT BETWEEN ?3 AND ?4))",
            params![key,data.time_zone,data.starts_on,data.ends_on], |row| row.get(0)
        ).map_err(db_error)?;
        if tx.query_row("SELECT EXISTS(SELECT 1 FROM academic_events WHERE semester_id=?1 AND (starts_on<date(?2, '-'||?4||' days') OR ends_on>date(?3, '+'||?4||' days')))",params![key,data.starts_on,data.ends_on,EVENT_MARGIN],|r|r.get::<_,bool>(0)).map_err(db_error)? {
            return Err("Ada kegiatan terlalu jauh dari rentang kuliah. Periksa kalender.".into());
        }
        if locked {
            return Err("Pertahankan zona waktu dan pastikan rentang semester mencakup semua tanggal pertemuan, termasuk tanggal asal.".into());
        }
    }
    let name = data.label.trim();
    let taken: bool = tx
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM semesters WHERE label=?1 AND id IS NOT ?2)",
            params![name, id],
            |row| row.get(0),
        )
        .map_err(db_error)?;
    if taken {
        return Err("Nama semester ini sudah dipakai. Pilih nama lain.".into());
    }
    let key = id.clone().unwrap_or_else(|| Uuid::new_v4().to_string());
    let sql = if id.is_some() {
        "UPDATE semesters SET label=?2, starts_on=?3, ends_on=?4, time_zone=?5,
            updated_at=unixepoch() WHERE id=?1 AND state <> 'archived'"
    } else {
        "INSERT INTO semesters (id,label,starts_on,ends_on,time_zone,state,created_at,updated_at)
         VALUES (?1,?2,?3,?4,?5,
            CASE WHEN EXISTS(SELECT 1 FROM semesters WHERE state='active') THEN 'planned' ELSE 'active' END,
            unixepoch(),unixepoch())"
    };
    let changed = tx
        .execute(
            sql,
            params![key, name, data.starts_on, data.ends_on, data.time_zone],
        )
        .map_err(db_error)?;
    if changed != 1 {
        return Err("Semester tidak tersedia. Buka ulang daftar semester.".into());
    }
    Ok(key)
}

pub fn activate(db: &mut Connection, id: String) -> Result<Vec<Semester>, String> {
    let tx = db
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(db_error)?;
    tx.execute(
        "UPDATE semesters SET state='planned',updated_at=unixepoch() WHERE state='active'",
        [],
    )
    .map_err(db_error)?;
    let count = tx.execute(
        "UPDATE semesters SET state='active', updated_at=unixepoch() WHERE id=?1 AND state IN ('planned','archived')",[id]
    ).map_err(db_error)?;
    if count != 1 {
        return Err("Semester pilihan tidak tersedia.".into());
    }
    crate::reminders::sync(&tx, crate::reminders::now())?;
    let rows = list(&tx)?;
    tx.commit().map_err(db_error)?;
    Ok(rows)
}

pub fn unfinished(db: &Connection, id: &str) -> Result<i64, String> {
    db.query_row(
        "SELECT count(*) FROM tasks t JOIN courses c ON c.id=t.course_id
        WHERE c.semester_id=?1 AND t.status<>'submitted'",
        [id],
        |r| r.get(0),
    )
    .map_err(db_error)
}

pub fn archive(db: &mut Connection, id: &str, expected: i64) -> Result<Vec<Semester>, String> {
    let tx = db
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(db_error)?;
    if unfinished(&tx, id)? != expected {
        return Err("Jumlah tugas berubah. Periksa lagi sebelum mengarsipkan.".into());
    }
    let changed=tx.execute("UPDATE semesters SET state='archived', updated_at=unixepoch() WHERE id=?1 AND state<>'archived'",[id]).map_err(db_error)?;
    if changed != 1 {
        return Err("Semester tidak tersedia.".into());
    }
    crate::reminders::sync(&tx, crate::reminders::now())?;
    let rows = list(&tx)?;
    tx.commit().map_err(db_error)?;
    Ok(rows)
}

#[derive(Serialize, Debug)]
pub struct AcademicData {
    events: Vec<Event>,
    pub lecturers: Vec<Lecturer>,
    pub rooms: Vec<Room>,
    pub courses: Vec<Course>,
    pub meetings: Vec<Meeting>,
}

#[derive(Serialize, Debug)]
#[serde(untagged)]
pub enum Reply {
    Data(AcademicData),
    Warning { conflicts: Vec<String> },
}

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum Change {
    SaveEvent {
        data: Event,
        original: Option<Event>,
    },
    RemoveEvent {
        title: String,
        starts_on: String,
    },
    Course {
        data: Course,
    },
    Lecturer {
        data: Lecturer,
    },
    Room {
        data: Room,
    },
    RemoveCourse {
        id: String,
    },
    RemoveLecturer {
        id: String,
    },
    RemoveRoom {
        id: String,
    },
    Meeting {
        data: Plan,
        confirmed: bool,
    },
    Cancel {
        id: String,
    },
}

pub(crate) fn clean(field: Option<String>) -> Option<String> {
    field.map(|s| s.trim().to_owned()).filter(|s| !s.is_empty())
}

pub(crate) fn checked_name(input: &str) -> Result<&str, String> {
    let name = input.trim();
    if name.is_empty() || name.chars().count() > 120 || name.chars().any(char::is_control) {
        return Err("Nama harus memuat 1 sampai 120 karakter.".into());
    }
    Ok(name)
}

fn write(result: rusqlite::Result<usize>, constraint: &str) -> Result<(), String> {
    match result {
        Ok(1) => Ok(()),
        Ok(_) => Err("Data sudah berubah. Buka ulang halaman ini.".into()),
        Err(e) if e.sqlite_error_code() == Some(rusqlite::ErrorCode::ConstraintViolation) => {
            Err(constraint.into())
        }
        Err(e) => Err(db_error(e)),
    }
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct Event {
    pub title: String,
    pub starts_on: String,
    pub ends_on: String,
    #[serde(default)]
    pub holiday: bool,
}
const EVENT_MARGIN: i64 = if cfg!(windows) { 90 } else { 0 };
impl Event {
    pub fn validate(&self, semester: &Semester) -> Result<(), String> {
        let first = crate::academics::date(&self.starts_on)?;
        let last = crate::academics::date(&self.ends_on)?;
        if self.title.trim().is_empty()
            || self.title.chars().count() > 120
            || first > last
            || (crate::academics::date(&semester.starts_on)? - first).whole_days() > EVENT_MARGIN
            || (last - crate::academics::date(&semester.ends_on)?).whole_days() > EVENT_MARGIN
        {
            return Err(
                "Periksa nama dan tanggal kegiatan. Kegiatan terlalu jauh dari rentang kuliah atau tanggal tidak valid.".into(),
            );
        }
        Ok(())
    }
}
pub fn events(db: &Connection, semester: &Semester) -> Result<Vec<Event>, String> {
    let mut stmt=db.prepare("SELECT title,starts_on,ends_on,holiday FROM academic_events WHERE semester_id=?1 ORDER BY starts_on,title").map_err(db_error)?;
    let rows = stmt
        .query_map([&semester.id], |r| {
            Ok(Event {
                title: r.get(0)?,
                starts_on: r.get(1)?,
                ends_on: r.get(2)?,
                holiday: r.get(3)?,
            })
        })
        .map_err(db_error)?;
    rows.collect::<Result<_, _>>().map_err(db_error)
}

fn academic_list(db: &Connection, semester: &Semester) -> Result<AcademicData, String> {
    let mut stmt = db
        .prepare("SELECT id,name,email,phone,notes FROM lecturers ORDER BY name COLLATE NOCASE")
        .map_err(db_error)?;
    let lecturers = stmt
        .query_map([], |r| {
            Ok(Lecturer {
                id: r.get(0)?,
                name: r.get(1)?,
                email: r.get(2)?,
                phone: r.get(3)?,
                notes: r.get(4)?,
            })
        })
        .map_err(db_error)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(db_error)?;
    let mut stmt = db
        .prepare("SELECT id,name,building FROM rooms ORDER BY name COLLATE NOCASE,building")
        .map_err(db_error)?;
    let rooms = stmt
        .query_map([], |r| {
            Ok(Room {
                id: r.get(0)?,
                name: r.get(1)?,
                building: r.get(2)?,
            })
        })
        .map_err(db_error)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(db_error)?;
    let mut stmt = db
        .prepare(
            "SELECT c.id,name,code,section,credits,coalesce(group_concat(cl.lecturer_id),'')
         FROM courses c LEFT JOIN course_lecturers cl ON cl.course_id=c.id
         WHERE semester_id=?1 GROUP BY c.id ORDER BY name COLLATE NOCASE,section",
        )
        .map_err(db_error)?;
    let courses = stmt
        .query_map([&semester.id], |r| {
            Ok(Course {
                id: r.get(0)?,
                name: r.get(1)?,
                code: r.get(2)?,
                section: r.get(3)?,
                credits: r.get(4)?,
                lecturer_ids: r
                    .get::<_, String>(5)?
                    .split_terminator(',')
                    .map(str::to_owned)
                    .collect(),
            })
        })
        .map_err(db_error)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(db_error)?;
    Ok(AcademicData {
        events: events(db, semester)?,
        lecturers,
        rooms,
        courses,
        meetings: schedule::list(db, semester)?,
    })
}

fn change_course(db: &Connection, semester_id: &str, data: Course) -> Result<(), String> {
    let name = checked_name(&data.name)?;
    if data.credits.is_some_and(|n| n <= 0) {
        return Err("SKS harus bilangan bulat positif.".into());
    }
    let query = if data.id.is_some() {
        "UPDATE courses SET name=?3,code=?4,section=?5,credits=?6,updated_at=unixepoch() WHERE id=?1 AND semester_id=?2"
    } else {
        "INSERT INTO courses(id,semester_id,name,code,section,credits,created_at,updated_at)
        VALUES(?1,?2,?3,?4,?5,?6,unixepoch(),unixepoch())"
    };
    let key = data.id.unwrap_or_else(|| Uuid::new_v4().to_string());
    write(
        db.execute(
            query,
            params![
                key,
                semester_id,
                name,
                clean(data.code),
                clean(data.section),
                data.credits
            ],
        ),
        "Kode dan kelas ini sudah ada di semester aktif.",
    )?;
    db.execute("DELETE FROM course_lecturers WHERE course_id=?1", [&key])
        .map_err(db_error)?;
    for id in data.lecturer_ids {
        write(
            db.execute(
                "INSERT INTO course_lecturers VALUES(?1,?2)",
                params![key, id],
            ),
            "Periksa kembali daftar dosen pengampu.",
        )?;
    }
    Ok(())
}

fn ensure_unused(db: &Connection, id: &str, query: &str) -> Result<(), String> {
    let linked = db
        .query_row(query, [id], |r| r.get::<_, String>(0))
        .optional()
        .map_err(db_error)?;
    if let Some(class) = linked {
        return Err(format!(
            "Masih terhubung dengan {class}. Lepas hubungan ini sebelum menghapus data."
        ));
    }
    Ok(())
}

#[derive(Serialize, Debug)]
pub struct Agenda {
    tasks: Vec<crate::tasks::TaskSummary>,
    offset_seconds: i64,
    academic: Option<AcademicData>,
}

pub fn agenda(db: &mut Connection, semester_id: Option<&str>) -> Result<Agenda, String> {
    let tx = db.transaction().map_err(db_error)?;
    let active = list(&tx)?.into_iter().find(|s| s.state == "active");
    if active.as_ref().map(|s| s.id.as_str()) != semester_id {
        return Err("Semester aktif berubah. Buka ulang aplikasi.".into());
    }
    let result = Agenda {
        tasks: crate::tasks::summaries(&tx, semester_id)?,
        offset_seconds: active.as_ref().map(schedule::offset).unwrap_or_default(),
        academic: active.as_ref().map(|s| academic_list(&tx, s)).transpose()?,
    };
    tx.commit().map_err(db_error)?;
    Ok(result)
}

pub fn academic_data(
    db: &mut Connection,
    semester_id: &str,
    change: Option<Change>,
) -> Result<Reply, String> {
    let tx = db
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(db_error)?;
    let semester = list(&tx)?
        .into_iter()
        .find(|s| s.id == semester_id && s.state == "active")
        .ok_or("Semester aktif berubah. Buka ulang aplikasi.")?;
    if let Some(change) = change {
        match change {
            Change::SaveEvent { data, original } => {
                data.validate(&semester)?;
                let result = if let Some(old) = original {
                    tx.execute("UPDATE academic_events SET title=?2,starts_on=?3,ends_on=?4,holiday=?5
                        WHERE semester_id=?1 AND title=?6 AND starts_on=?7 AND ends_on=?8 AND holiday=?9",
                        params![semester_id,data.title.trim(),data.starts_on,data.ends_on,data.holiday,old.title,old.starts_on,old.ends_on,old.holiday])
                } else {
                    tx.execute(
                        "INSERT INTO academic_events VALUES(?1,?2,?3,?4,?5)",
                        params![
                            semester_id,
                            data.title.trim(),
                            data.starts_on,
                            data.ends_on,
                            data.holiday
                        ],
                    )
                };
                write(
                    result,
                    "Kegiatan dengan nama dan tanggal mulai ini sudah ada.",
                )?;
            }
            Change::RemoveEvent { title, starts_on } => {
                tx.execute("DELETE FROM academic_events WHERE semester_id=?1 AND title=?2 AND starts_on=?3",params![semester_id,title,starts_on]).map_err(db_error)?;
            }
            Change::Course { data } => change_course(&tx, semester_id, data)?,
            Change::Lecturer { data } => {
                let name = checked_name(&data.name)?;
                let sql = if data.id.is_some() {
                    "UPDATE lecturers SET name=?2,email=?3,phone=?4,notes=?5,updated_at=unixepoch() WHERE id=?1"
                } else {
                    "INSERT INTO lecturers(id,name,email,phone,notes,created_at,updated_at)
                     VALUES(?1,?2,?3,?4,?5,unixepoch(),unixepoch())"
                };
                write(
                    tx.execute(
                        sql,
                        params![
                            data.id.unwrap_or_else(|| Uuid::new_v4().to_string()),
                            name,
                            clean(data.email),
                            clean(data.phone),
                            clean(data.notes)
                        ],
                    ),
                    "Periksa data dosen.",
                )?;
            }
            Change::Room { data } => {
                let name = checked_name(&data.name)?;
                let sql = if data.id.is_some() {
                    "UPDATE rooms SET name=?2,building=?3,updated_at=unixepoch() WHERE id=?1"
                } else {
                    "INSERT INTO rooms(id,name,building,created_at,updated_at)
                     VALUES(?1,?2,?3,unixepoch(),unixepoch())"
                };
                write(
                    tx.execute(
                        sql,
                        params![
                            data.id.unwrap_or_else(|| Uuid::new_v4().to_string()),
                            name,
                            clean(data.building)
                        ],
                    ),
                    "Ruangan ini sudah ada di gedung yang sama.",
                )?;
            }
            Change::RemoveCourse { id } => {
                ensure_unused(
                    &tx,
                    &id,
                    "SELECT 'tugas ' || title FROM tasks WHERE course_id=?1 LIMIT 1",
                )?;
                tx.execute("DELETE FROM course_lecturers WHERE course_id=?1", [&id])
                    .map_err(db_error)?;
                write(tx.execute("DELETE FROM courses WHERE id=?1 AND semester_id=?2",params![id,semester_id]),
                    "Mata kuliah masih punya riwayat pertemuan, termasuk pertemuan yang dibatalkan.")?;
            }
            Change::RemoveLecturer { id } => {
                ensure_unused(
                    &tx,
                    &id,
                    "SELECT c.name || ' di ' || s.label FROM course_lecturers cl
                    JOIN courses c ON c.id=cl.course_id JOIN semesters s ON s.id=c.semester_id
                    WHERE cl.lecturer_id=?1 LIMIT 1",
                )?;
                write(
                    tx.execute("DELETE FROM lecturers WHERE id=?1", [id]),
                    "Dosen masih terhubung ke mata kuliah. Lepas penugasan dosen terlebih dahulu.",
                )?;
            }
            Change::RemoveRoom { id } => {
                ensure_unused(
                    &tx,
                    &id,
                    "SELECT c.name || ' di ' || s.label FROM meetings m
                    JOIN courses c ON c.id=m.course_id JOIN semesters s ON s.id=c.semester_id
                    WHERE m.room_id=?1 LIMIT 1",
                )?;
                write(tx.execute("DELETE FROM rooms WHERE id=?1",[id]),"Ruangan masih dipakai dalam riwayat pertemuan. Periksa juga kelas yang dibatalkan.")?;
            }
            Change::Meeting { data, confirmed } => {
                let (conflicts, _) = schedule::save(&tx, &semester, data, confirmed, false)?;
                if !conflicts.is_empty() {
                    return Ok(Reply::Warning { conflicts });
                }
            }
            Change::Cancel { id } => {
                write(tx.execute("UPDATE meetings SET state='cancelled',updated_at=unixepoch()
                 WHERE id=?1 AND state='scheduled' AND course_id IN (SELECT id FROM courses WHERE semester_id=?2)",
                            params![id,semester_id]),"Pertemuan tidak tersedia.")?;
            }
        }
        crate::reminders::sync(&tx, crate::reminders::now())?;
    }
    let data = academic_list(&tx, &semester)?;
    tx.commit().map_err(db_error)?;
    Ok(Reply::Data(data))
}

#[cfg(test)]
mod tests;
