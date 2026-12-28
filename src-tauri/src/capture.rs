use crate::{
    academics::{date, SemesterInput},
    db::{self, checked_name, clean, db_error},
    reminders,
    schedule::{self, Plan},
    tasks::{self, Item, Task},
};
use rusqlite::{params, Connection, TransactionBehavior};
use serde::{Deserialize, Serialize};
use time::{macros::format_description, PrimitiveDateTime};
use uuid::Uuid;

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Draft {
    label: String,
    starts_on: String,
    ends_on: String,
    weeks: u16,
    zone: String,
    events: Vec<db::Event>,
    courses: Vec<Class>,
    notes: Vec<String>,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Class {
    name: String,
    section: String,
    lecturers: Vec<String>,
    meetings: Vec<Slot>,
    tasks: Vec<Work>,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Slot {
    #[serde(skip_serializing)]
    replaces: Vec<Plan>,
    day: String,
    start: String,
    end: String,
    weekly: bool,
    kind: String,
    room: String,
    building: String,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Work {
    title: String,
    due: String,
    requirements: String,
    checklist: Vec<String>,
}

#[derive(Default, Serialize, Debug)]
pub struct Report {
    semester: bool,
    planned: bool,
    events: usize,
    courses: usize,
    lecturers: usize,
    rooms: usize,
    meetings: usize,
    tasks: usize,
    skipped: usize,
    conflicts: Vec<String>,
}

impl Draft {
    pub fn check(&self) -> Result<(), String> {
        if self.courses.is_empty()
            && self.events.is_empty()
            && self.label.trim().is_empty()
            && self.starts_on.is_empty()
            && self.ends_on.is_empty()
            && self.weeks == 0
        {
            return Err(
                "Tidak ada data kuliah yang terbaca. Coba teks atau gambar yang lebih jelas."
                    .into(),
            );
        }
        if self.events.len() > 100
            || self.courses.len() > 60
            || self.courses.iter().any(|c| {
                c.meetings.len() > 60
                    || c.tasks.len() > 60
                    || c.lecturers.len() > 20
                    || c.tasks.iter().any(|w| w.checklist.len() > 100)
            })
            || self
                .courses
                .iter()
                .map(|c| c.meetings.len() + c.tasks.len())
                .sum::<usize>()
                > 200
        {
            return Err("Terlalu banyak entri. Bagi dokumen menjadi beberapa bagian.".into());
        }
        Ok(())
    }
}

// Jangan pilih salah satu secara acak jika dua dosen memiliki nama yang sama.
fn lookup(
    db: &Connection,
    sql: &str,
    args: impl rusqlite::Params,
    name: &str,
) -> Result<Option<String>, String> {
    let mut stmt = db.prepare(sql).map_err(db_error)?;
    let mut rows = stmt.query(args).map_err(db_error)?;
    let Some(first) = rows.next().map_err(db_error)? else {
        return Ok(None);
    };
    let id = first.get(0).map_err(db_error)?;
    if rows.next().map_err(db_error)?.is_some() {
        return Err(format!(
            "Ada beberapa data bernama {name}. Bedakan nama, kelas, atau gedung sebelum menyimpan."
        ));
    }
    Ok(Some(id))
}

fn key() -> String {
    Uuid::new_v4().to_string()
}

fn link_class(
    db: &Connection,
    semester_id: &str,
    class: &Class,
    report: &mut Report,
) -> Result<String, String> {
    let name = checked_name(&class.name)?;
    let section = clean(Some(class.section.clone()));
    if let Some(s) = &section {
        checked_name(s)?;
    }
    let existing=lookup(db,"SELECT id FROM courses WHERE semester_id=?1 AND trim(name)=?2 COLLATE NOCASE AND (?3 IS NULL OR trim(section)=?3 COLLATE NOCASE)",
        params![semester_id,name,section],name)?;
    let course = if let Some(id) = existing {
        id
    } else {
        let id = key();
        db.execute("INSERT INTO courses(id,semester_id,name,section,created_at,updated_at) VALUES(?1,?2,?3,?4,unixepoch(),unixepoch())",params![id,semester_id,name,section]).map_err(db_error)?;
        report.courses += 1;
        id
    };
    for lecturer in &class.lecturers {
        let label = checked_name(lecturer)?;
        let id = if let Some(id) = lookup(
            db,
            "SELECT id FROM lecturers WHERE trim(name)=?1 COLLATE NOCASE",
            [label],
            label,
        )? {
            id
        } else {
            let id = key();
            db.execute("INSERT INTO lecturers(id,name,created_at,updated_at) VALUES(?1,?2,unixepoch(),unixepoch())",params![id,label]).map_err(db_error)?;
            report.lecturers += 1;
            id
        };
        db.execute(
            "INSERT INTO course_lecturers VALUES(?1,?2) ON CONFLICT DO NOTHING",
            params![course, id],
        )
        .map_err(db_error)?;
    }
    Ok(course)
}

fn room(db: &Connection, slot: &Slot, report: &mut Report) -> Result<Option<String>, String> {
    if slot.room.trim().is_empty() && slot.building.trim().is_empty() {
        return Ok(None);
    }
    let name = checked_name(&slot.room)?;
    let building = clean(Some(slot.building.clone()));
    if let Some(s) = &building {
        checked_name(s)?;
    }
    if let Some(id)=lookup(db,"SELECT id FROM rooms WHERE trim(name)=?1 COLLATE NOCASE AND (?2 IS NULL OR trim(building)=?2 COLLATE NOCASE)",params![name,building],name)?{return Ok(Some(id))}
    let id = key();
    db.execute("INSERT INTO rooms(id,name,building,created_at,updated_at) VALUES(?1,?2,?3,unixepoch(),unixepoch())",params![id,name,building]).map_err(db_error)?;
    report.rooms += 1;
    Ok(Some(id))
}

pub fn save(
    db: &mut Connection,
    draft: Draft,
    target: Option<String>,
    input: Option<SemesterInput>,
    confirmed: bool,
) -> Result<Report, String> {
    draft.check()?;
    let tx = db
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(db_error)?;
    let mut report = Report::default();
    if let Some(id) = &target {
        if !db::list(&tx)?
            .iter()
            .any(|s| s.id == *id && s.state == "active")
        {
            return Err("Semester aktif berubah. Buka ulang pratinjau.".into());
        }
    }
    let id = if let Some(data) = input {
        report.semester = true;
        Some(db::write_semester(&tx, target, data)?)
    } else {
        target
    };
    let semester = db::list(&tx)?
        .into_iter()
        .find(|s| Some(&s.id) == id.as_ref());
    report.planned = semester.as_ref().is_some_and(|s| s.state == "planned");
    let has_events = !draft.events.is_empty();
    for event in draft.events {
        let sem = semester.as_ref().ok_or("Pilih semester untuk kalender.")?;
        event.validate(sem)?;
        let changed=tx.execute("INSERT INTO academic_events VALUES(?1,?2,?3,?4,?5) ON CONFLICT(semester_id,title,starts_on) DO NOTHING",
            params![sem.id,event.title.trim(),event.starts_on,event.ends_on,event.holiday]).map_err(db_error)?;
        if changed==0 && !tx.query_row("SELECT EXISTS(SELECT 1 FROM academic_events WHERE semester_id=?1 AND title=?2 AND starts_on=?3 AND ends_on=?4 AND holiday=?5)",params![sem.id,event.title.trim(),event.starts_on,event.ends_on,event.holiday],|r|r.get::<_,bool>(0)).map_err(db_error)? {
            return Err(format!("Kegiatan {} sudah ada dengan detail berbeda. Periksa kalender dulu.",event.title));
        }
        report.events += changed;
    }
    let mut count = 0;
    for class in draft.courses {
        let course = if class.name.trim().is_empty() {
            if !class.meetings.is_empty()
                || !class.lecturers.is_empty()
                || !class.section.trim().is_empty()
            {
                return Err("Isi nama mata kuliah untuk dosen dan jadwal.".into());
            }
            None
        } else {
            let sem = semester
                .as_ref()
                .ok_or("Pilih atau buat semester untuk mata kuliah ini.")?;
            Some(link_class(&tx, &sem.id, &class, &mut report)?)
        };
        if let (Some(sem), Some(course_id)) = (&semester, &course) {
            for slot in class.meetings {
                let first = date(&slot.day)?;
                let until = slot.weekly.then(|| sem.ends_on.clone());
                let expected = if slot.weekly {
                    ((date(&sem.ends_on)? - first).whole_days() / 7 + 1).max(0) as usize
                } else {
                    1
                };
                let plan = Plan {
                    id: None,
                    course_id: course_id.clone(),
                    room_id: room(&tx, &slot, &mut report)?,
                    kind: slot.kind,
                    day: slot.day,
                    start: slot.start,
                    end: slot.end,
                    repeat_until: until,
                };
                let mut plans = vec![];
                if slot.replaces.is_empty() {
                    plans.push(plan);
                } else {
                    if slot.replaces.len() > 53 || (!slot.weekly && slot.replaces.len() > 1) {
                        return Err("Periksa cakupan revisi jadwal.".into());
                    }
                    let current = schedule::list(&tx, sem)?;
                    let delta = first - date(&slot.replaces[0].day)?;
                    for old in slot.replaces {
                        if old.course_id != *course_id
                            || !current.iter().any(|m| !m.cancelled && m.plan == old)
                        {
                            return Err("Jadwal berubah. Buka ulang pratinjau revisi.".into());
                        }
                        let day = date(&old.day)?
                            .checked_add(delta)
                            .ok_or("Tanggal revisi tidak valid.")?;
                        plans.push(Plan {
                            id: old.id,
                            day: day.to_string(),
                            repeat_until: None,
                            ..plan.clone()
                        });
                    }
                }
                let inserting = plans[0].id.is_none();
                for plan in plans {
                    let (conflicts, mut added) =
                        schedule::save(&tx, sem, plan.clone(), confirmed, inserting)?;
                    if !conflicts.is_empty() {
                        report.conflicts.extend(
                            conflicts
                                .into_iter()
                                .map(|s| format!("{} dengan {s}", class.name)),
                        );
                        // Include this slot in the remaining checks. The transaction rolls back below.
                        added = schedule::save(&tx, sem, plan, true, inserting)?.1;
                    }
                    report.meetings += added;
                    if inserting {
                        report.skipped += expected.saturating_sub(added);
                    }
                }
            }
        }
        let allowed: Vec<_> = course
            .iter()
            .map(|id| (id.clone(), class.name.clone()))
            .collect();
        for work in class.tasks {
            let due_at = if work.due.trim().is_empty() {
                None
            } else {
                let sem = semester
                    .as_ref()
                    .filter(|_| course.is_some())
                    .ok_or("Pilih mata kuliah jika tugas punya tenggat.")?;
                let dt = PrimitiveDateTime::parse(
                    &work.due,
                    format_description!("[year]-[month]-[day]T[hour]:[minute]"),
                )
                .map_err(|_| "Periksa tanggal dan jam tenggat.")?;
                Some(dt.assume_utc().unix_timestamp() - schedule::offset(sem))
            };
            let exists:bool=tx.query_row("SELECT EXISTS(SELECT 1 FROM tasks WHERE course_id IS ?1 AND trim(title)=?2 COLLATE NOCASE AND due_at IS ?3)", params![course,work.title.trim(),due_at],|r|r.get(0)).map_err(db_error)?;
            if exists {
                report.skipped += 1;
                continue;
            }
            let task = Task {
                id: None,
                title: work.title,
                estimate_minutes: None,
                course_id: course.clone(),
                due_at,
                requirements: Some(work.requirements),
                description: None,
                work_type: None,
                submission_url: None,
                priority: "normal".into(),
                status: if course.is_some() { "todo" } else { "draft" }.into(),
                submitted_at: None,
                checklist: work
                    .checklist
                    .into_iter()
                    .map(|label| Item {
                        id: None,
                        label,
                        is_done: false,
                    })
                    .collect(),
            };
            tasks::save(&tx, task, &allowed)?;
            report.tasks += 1;
        }
        count += 1;
    }
    if count == 0 && !report.semester && !has_events {
        return Err("Belum ada data untuk disimpan.".into());
    }
    if !report.conflicts.is_empty() {
        return Ok(report);
    }
    reminders::sync(&tx, reminders::now())?;
    tx.commit().map_err(db_error)?;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::path::Path;

    fn semester() -> SemesterInput {
        SemesterInput {
            label: "Genap 2027".into(),
            starts_on: "2027-03-01".into(),
            ends_on: "2027-06-20".into(),
            time_zone: "Asia/Jakarta".into(),
        }
    }

    fn example() -> Draft {
        serde_json::from_value(json!({"courses":[
          {"name":"Struktur Data","section":"A","lecturers":["Dian"],
           "meetings":[{"day":"2027-03-01","start":"08:00","end":"09:40","weekly":true,"kind":"lecture","room":"Lab 02"}],
           "tasks":[{"title":"Linked list","due":"2027-03-12T18:00","checklist":["Uji program"]}]},
          {"name":"Basis Data","lecturers":["Adi"],
           "meetings":[{"day":"2027-03-03","start":"08:00","end":"09:40","weekly":true,"kind":"lab","room":"301"}]}
        ]})).unwrap()
    }

    #[test]
    fn calendar_and_revisions_are_atomic() {
        let mut db = db::open(Path::new(":memory:")).unwrap();
        let mut d = example();
        d.events=serde_json::from_value(json!([{"title":"Libur","starts_on":"2027-03-08","ends_on":"2027-03-08","holiday":true}])).unwrap();
        let report = save(&mut db, d, None, Some(semester()), false).unwrap();
        assert_eq!((report.events, report.meetings, report.skipped), (1, 31, 1));
        let sem = db::list(&db).unwrap().remove(0);
        let mut edit = example();
        edit.courses.truncate(1);
        edit.courses[0].tasks.clear();
        let old = schedule::list(&db, &sem).unwrap().remove(0).plan;
        let slot = &mut edit.courses[0].meetings[0];
        slot.replaces = vec![old.clone()];
        slot.weekly = false;
        slot.room = "Lab baru".into();
        let report = save(&mut db, edit, Some(sem.id.clone()), None, false).unwrap();
        assert_eq!((report.meetings, report.rooms), (1, 1));
        let current = schedule::list(&db, &sem).unwrap();
        assert_eq!(current.len(), 31);
        assert_eq!(current[0].plan.id, old.id);
        assert_ne!(current[0].plan.room_id, old.room_id);
        let next = current
            .iter()
            .find(|m| m.plan.course_id == old.course_id && m.plan.day == "2027-03-15")
            .unwrap();
        assert_eq!(next.plan.room_id, old.room_id);
        let mut stale = example();
        stale.courses[0].meetings[0].replaces = vec![old];
        stale.events = serde_json::from_value(
            json!([{"title":"UTS","starts_on":"2027-03-11","ends_on":"2027-03-12"}]),
        )
        .unwrap();
        assert!(save(&mut db, stale, Some(sem.id), None, true).is_err());
        assert_eq!(
            db::events(&db, &db::list(&db).unwrap()[0]).unwrap().len(),
            1
        );
    }

    #[test]
    fn event_only_and_invalid_dates() {
        let mut db = db::open(Path::new(":memory:")).unwrap();
        let id = db::save(&mut db, None, semester()).unwrap()[0].id.clone();
        for (end, valid) in [
            ("2027-03-04", true),
            ("2027-03-04", true),
            ("2027-07-01", false),
            ("2027-03-03", false),
        ] {
            let d = serde_json::from_value(
                json!({"events":[{"title":"UTS","starts_on":"2027-03-04","ends_on":end}]}),
            )
            .unwrap();
            assert_eq!(
                save(&mut db, d, Some(id.clone()), None, false).is_ok(),
                valid
            );
        }
        let sem = &db::list(&db).unwrap()[0];
        assert_eq!(db::events(&db, sem).unwrap().len(), 1);
    }
    #[test]
    fn one_upload_and_repeat() {
        let mut db = db::open(Path::new(":memory:")).unwrap();
        let r = save(&mut db, example(), None, Some(semester()), false).unwrap();
        assert_eq!(
            (r.courses, r.lecturers, r.rooms, r.meetings, r.tasks),
            (2, 2, 2, 32, 1)
        );
        let due: String = db
            .query_row(
                "SELECT datetime(due_at,'unixepoch') FROM tasks",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(due, "2027-03-12 11:00:00");
        let id = db::list(&db).unwrap().remove(0).id;
        let r = save(&mut db, example(), Some(id), None, false).unwrap();
        assert_eq!(
            (
                r.courses,
                r.lecturers,
                r.rooms,
                r.meetings,
                r.tasks,
                r.skipped
            ),
            (0, 0, 0, 0, 0, 33)
        );
    }

    #[test]
    fn conflict_requires_confirmation() {
        let mut db = db::open(Path::new(":memory:")).unwrap();
        for confirm in [false, true] {
            let mut draft = example();
            draft.courses[1].meetings[0].day = "2027-03-01".into();
            let r = save(&mut db, draft, None, Some(semester()), confirm).unwrap();
            assert_eq!(r.conflicts.len(), if confirm { 0 } else { 16 });
            assert_eq!(db::list(&db).unwrap().len(), usize::from(confirm));
        }
    }

    #[test]
    fn invalid_last_entry_rolls_back_everything() {
        let mut db = db::open(Path::new(":memory:")).unwrap();
        let mut draft = example();
        draft.courses[1].meetings[0].end = "07:00".into();
        assert!(save(&mut db, draft, None, Some(semester()), false).is_err());
        assert!(db::list(&db).unwrap().is_empty());
        let r = save(&mut db, example(), None, Some(semester()), false).unwrap();
        assert_eq!((r.lecturers, r.rooms, r.tasks), (2, 2, 1));
    }

    #[test]
    fn unassigned_task_stays_a_draft() {
        let mut db = db::open(Path::new(":memory:")).unwrap();
        let draft =
            serde_json::from_value(json!({"courses":[{"tasks":[{"title":"Kerjakan kuis"}]}]}))
                .unwrap();
        save(&mut db, draft, None, None, false).unwrap();
        let state: String = db
            .query_row(
                "SELECT status FROM tasks WHERE course_id IS NULL AND due_at IS NULL",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(state, "draft");
    }
}
