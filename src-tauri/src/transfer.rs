use crate::{
    academics,
    db::{self, db_error},
    reminders,
};
use rusqlite::{params_from_iter, types::Value as Sql, Connection, TransactionBehavior};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{collections::BTreeMap, fs, io::Write, path::Path};
use uuid::Uuid;

// Urutan induk ke anak. Nama tabel dan kolom selalu berasal dari aplikasi.
const TABLES: [&str; 13] = [
    "semesters",
    "academic_events",
    "lecturers",
    "rooms",
    "courses",
    "course_lecturers",
    "meetings",
    "tasks",
    "checklist_items",
    "study_turns",
    "reports",
    "reminder_options",
    "reminders",
];
const FORMAT: &str = "mas-rudex/5";
const DELETED: &str = "sebelum-penghapusan.json";
const MANUAL: &str = "cadangan.json";
const PREVIOUS: &str = "sebelum-pemulihan.json";
const INVALID: &str = "Isi cadangan tidak valid atau tidak lengkap. Pilih file lain.";
const WRITE_ERROR: &str = "File belum bisa disimpan. Periksa izin folder dan ruang penyimpanan.";
// ponytail: satu dokumen JSON di memori. Gunakan pembacaan bertahap jika data melebihi 32 MiB.
pub const COPIES: [&str; 3] = [MANUAL, PREVIOUS, DELETED];
pub const LIMIT: u64 = 32 * 1024 * 1024;
const LARGE: &str = "Ukuran data melebihi batas 32 MiB untuk format ini.";

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct CopyData {
    format: String,
    created_at: i64,
    tables: BTreeMap<String, Vec<BTreeMap<String, Value>>>,
}

pub(crate) fn snapshot(db: &Connection) -> Result<String, String> {
    let mut tables = BTreeMap::new();
    for name in TABLES {
        let mut stmt = db
            .prepare(&format!("SELECT * FROM {name}"))
            .map_err(db_error)?;
        let columns: Vec<String> = stmt.column_names().map(str::to_owned).collect();
        let mut rows = stmt.query([]).map_err(db_error)?;
        let mut records = Vec::new();
        while let Some(row) = rows.next().map_err(db_error)? {
            let mut record = BTreeMap::new();
            for (i, column) in columns.iter().enumerate() {
                let value = match row.get(i).map_err(db_error)? {
                    Sql::Null => Value::Null,
                    Sql::Integer(n) => Value::from(n),
                    Sql::Text(s) => Value::String(s),
                    _ => return Err(INVALID.into()),
                };
                record.insert(column.clone(), value);
            }
            records.push(record);
        }
        tables.insert(name.to_owned(), records);
    }
    let data = CopyData {
        format: FORMAT.into(),
        created_at: reminders::now(),
        tables,
    };
    let text = serde_json::to_string(&data).map_err(|_| INVALID)?;
    if text.len() as u64 > LIMIT {
        return Err(LARGE.into());
    }
    Ok(text)
}

fn decode(text: &str) -> Result<CopyData, String> {
    if text.len() as u64 > LIMIT {
        return Err(LARGE.into());
    }
    let mut data: CopyData = serde_json::from_str(text).map_err(|_| INVALID)?;
    if data.format == "mas-rudex/1" && !data.tables.contains_key("study_turns") {
        data.tables.insert("study_turns".into(), vec![]);
        data.format = "mas-rudex/2".into();
    }
    if data.format == "mas-rudex/2" && !data.tables.contains_key("reports") {
        data.tables.insert("reports".into(), vec![]);
        data.format = "mas-rudex/3".into();
    }
    if data.format == "mas-rudex/3" {
        for task in data.tables.get_mut("tasks").ok_or(INVALID)? {
            task.entry("estimate_minutes".to_owned())
                .or_insert(Value::Null);
        }
        data.format = "mas-rudex/4".into();
    }
    if data.format == "mas-rudex/4" && !data.tables.contains_key("academic_events") {
        data.tables.insert("academic_events".into(), vec![]);
        data.format = FORMAT.into();
    }
    if data.format != FORMAT {
        return Err("Versi cadangan ini belum didukung.".into());
    }
    if !(0..=253402300799).contains(&data.created_at)
        || data.tables.len() != TABLES.len()
        || TABLES.iter().any(|name| !data.tables.contains_key(*name))
        || data.tables["reminder_options"].len() != 1
    {
        return Err(INVALID.into());
    }
    for row in &data.tables["reports"] {
        crate::report::validate_stored(row.get("content").and_then(Value::as_str).ok_or(INVALID)?)?;
    }
    Ok(data)
}

fn replace(db: &Connection, data: &CopyData) -> Result<(), String> {
    for name in TABLES.iter().rev() {
        db.execute(&format!("DELETE FROM {name}"), [])
            .map_err(db_error)?;
    }
    for name in TABLES {
        let mut info = db
            .prepare("SELECT name,type FROM pragma_table_info(?1) ORDER BY cid")
            .map_err(db_error)?;
        let columns = info
            .query_map([name], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
            })
            .map_err(db_error)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(db_error)?;
        let placeholders = vec!["?"; columns.len()].join(",");
        let mut insert = db
            .prepare(&format!("INSERT INTO {name} VALUES ({placeholders})"))
            .map_err(db_error)?;
        for row in &data.tables[name] {
            if row.len() != columns.len() {
                return Err(INVALID.into());
            }
            let mut values = Vec::with_capacity(columns.len());
            for (key, kind) in &columns {
                let cell = match row.get(key) {
                    Some(Value::Null) if key != "id" => Sql::Null,
                    Some(Value::Number(n)) if kind == "INTEGER" => {
                        Sql::Integer(n.as_i64().ok_or(INVALID)?)
                    }
                    Some(Value::String(s)) if kind == "TEXT" && !s.contains('\0') => {
                        if key == "id" && (s.is_empty() || s == "new" || s == "search") {
                            return Err(INVALID.into());
                        }
                        Sql::Text(s.clone())
                    }
                    _ => return Err(INVALID.into()),
                };
                values.push(cell);
            }
            insert
                .execute(params_from_iter(values))
                .map_err(|_| INVALID)?;
        }
    }
    let invalid: bool = db.query_row(
        "SELECT EXISTS(SELECT 1 FROM tasks WHERE due_at NOT BETWEEN -62135596800 AND 253402300799
           OR due_at%60<>0 OR submitted_at NOT BETWEEN 0 AND 253402300799)
        OR EXISTS(SELECT 1 FROM meetings m WHERE m.starts_at NOT BETWEEN -62135629200 AND 253402300799
              OR m.ends_at NOT BETWEEN -62135629200 AND 253402300799
              OR m.starts_at%60<>0 OR m.ends_at%60<>0)
        OR EXISTS(SELECT 1 FROM reminder_options WHERE task_min=second_min)
        OR EXISTS(SELECT 1 FROM reminders WHERE fire_at NOT BETWEEN -62200000000 AND 253402300799)",
        [], |r| r.get(0),
    ).map_err(db_error)?;
    if invalid {
        return Err(INVALID.into());
    }
    for semester in db::list(db)? {
        for event in db::events(db, &semester)? {
            event.validate(&semester)?;
        }
        let dates = academics::date(&semester.starts_on)?..=academics::date(&semester.ends_on)?;
        for meeting in crate::schedule::list(db, &semester)? {
            if !dates.contains(&academics::date(&meeting.slot_date)?)
                || !dates.contains(&academics::date(&meeting.plan.day)?)
                || meeting.plan.end <= meeting.plan.start
            {
                return Err(INVALID.into());
            }
        }
    }
    reminders::sync(db, reminders::now())
}

// Tulis sampai selesai sebelum mengganti salinan yang masih bisa dipakai.
pub(crate) fn write_file(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let temp = path.with_extension(format!("{}.tmp", Uuid::new_v4()));
    let mut file = fs::File::create_new(&temp).map_err(|_| WRITE_ERROR)?;
    let result = file.write_all(bytes).and_then(|_| file.sync_all());
    drop(file);
    if result.and_then(|_| fs::rename(&temp, path)).is_err() {
        let _ = fs::remove_file(temp);
        return Err(WRITE_ERROR.into());
    }
    Ok(())
}

fn timestamp(path: &Path) -> Option<u64> {
    fs::metadata(path)
        .ok()?
        .modified()
        .ok()?
        .duration_since(std::time::UNIX_EPOCH)
        .ok()
        .map(|t| t.as_secs())
}

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum Action {
    #[cfg(windows)]
    Trash,
    #[cfg(windows)]
    TrashItem {
        id: String,
        restore: bool,
    },
    #[cfg(windows)]
    Reset {
        confirmation: String,
    },
    Status,
    Backup,
    Export {
        password: String,
    },
    Decrypt {
        password: String,
        text: String,
    },
    Read {
        previous: bool,
    },
    ReadDeleted,
    Remove {
        semester_id: String,
        course_id: Option<String>,
        expected: Option<Value>,
        keep_tasks: bool,
    },
    Preview {
        text: String,
    },
    Restore {
        text: String,
    },
}

// Gunakan transaksi yang sama untuk memeriksa cakupan, membuat cadangan dan menghapus.
fn remove(
    db: &mut Connection,
    local: (&Path, Option<&crate::security::Key>),
    semester: &str,
    course: Option<&str>,
    expected: Option<Value>,
    keep: bool,
) -> Result<Value, String> {
    let tx = db
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(db_error)?;
    let scope = "SELECT id FROM courses WHERE semester_id=?1 AND (?2 IS NULL OR id=?2)";
    let args = rusqlite::params![semester, course];
    let preview = tx
        .query_row(
            &format!(
                "SELECT
        coalesce(c.name,s.label), s.state,
        (SELECT count(*) FROM courses WHERE id IN ({scope})),
        (SELECT count(*) FROM meetings WHERE course_id IN ({scope})),
        (SELECT count(*) FROM tasks WHERE course_id IN ({scope})),
        (SELECT count(*) FROM reports r JOIN tasks t ON t.id=r.task_id WHERE course_id IN ({scope}))
        FROM semesters s LEFT JOIN courses c ON c.semester_id=s.id AND c.id=?2
        WHERE s.id=?1 AND (?2 IS NULL OR (c.id IS NOT NULL AND s.state='active'))"
            ),
            args,
            |row| {
                Ok(
                    json!({"name":row.get::<_,String>(0)?,"state":row.get::<_,String>(1)?,
            "courses":row.get::<_,i64>(2)?,"meetings":row.get::<_,i64>(3)?,
            "tasks":row.get::<_,i64>(4)?,"reports":row.get::<_,i64>(5)?}),
                )
            },
        )
        .map_err(|_| "Semester atau mata kuliah sudah berubah. Buka ulang daftarnya.")?;
    let Some(expected) = expected else {
        return Ok(preview);
    };
    if preview != expected {
        return Err("Isi data berubah. Periksa ulang sebelum menghapus.".into());
    }
    let backup = snapshot(&tx)?;
    let work = if keep {
        "UPDATE tasks SET course_id=NULL,status='draft',due_at=NULL,submitted_at=NULL,updated_at=unixepoch()"
    } else {
        "DELETE FROM tasks"
    };
    for command in [work, "DELETE FROM meetings", "DELETE FROM course_lecturers"] {
        tx.execute(&format!("{command} WHERE course_id IN ({scope})"), args)
            .map_err(db_error)?;
    }
    tx.execute(
        "DELETE FROM courses WHERE semester_id=?1 AND (?2 IS NULL OR id=?2)",
        args,
    )
    .map_err(db_error)?;
    if course.is_none() {
        tx.execute("DELETE FROM semesters WHERE id=?1", [semester])
            .map_err(db_error)?;
    }
    reminders::sync(&tx, reminders::now())?;
    crate::security::save_local(&local.0.join(DELETED), local.1, &backup)?;
    tx.commit().map_err(db_error)?;
    Ok(preview)
}

pub fn run_secure(
    key: Option<&crate::security::Key>,
    db: &mut Connection,
    dir: &Path,
    downloads: Option<&Path>,
    action: Action,
) -> Result<Value, String> {
    let manual = dir.join(MANUAL);
    let previous = dir.join(PREVIOUS);
    match action {
        #[cfg(windows)]
        Action::Trash => crate::bin_data::list(db),
        #[cfg(windows)]
        Action::TrashItem { id, restore } => {
            let tx = db
                .transaction_with_behavior(TransactionBehavior::Immediate)
                .map_err(db_error)?;
            let result = crate::bin_data::take(&tx, &id, restore)?;
            tx.commit().map_err(db_error)?;
            Ok(result)
        }
        #[cfg(windows)]
        Action::Reset { confirmation } => {
            if confirmation != "HAPUS SEMUA" {
                return Err("Konfirmasi belum sesuai.".into());
            }
            let tx = db
                .transaction_with_behavior(TransactionBehavior::Immediate)
                .map_err(db_error)?;
            crate::bin_data::clear(&tx)?;
            for name in TABLES.iter().rev() {
                tx.execute(&format!("DELETE FROM {name}"), [])
                    .map_err(db_error)?;
            }
            tx.execute("INSERT INTO reminder_options VALUES(1,15,1440,60)", [])
                .map_err(db_error)?;
            tx.commit().map_err(db_error)?;
            let mut failed = Vec::new();
            for file in [MANUAL, PREVIOUS, DELETED, "ai-profile.bin"] {
                if let Err(e) = fs::remove_file(dir.join(file)) {
                    if e.kind() != std::io::ErrorKind::NotFound {
                        failed.push(file);
                    }
                }
            }
            Ok(json!(failed))
        }
        Action::Status => Ok(
            json!({"manual":timestamp(&manual),"previous":timestamp(&previous),"deleted":timestamp(&dir.join(DELETED))}),
        ),
        Action::Decrypt { password, text } => {
            crate::security::import(&password, &text).map(Value::String)
        }
        Action::Backup | Action::Export { .. } => {
            let tx = db.transaction().map_err(db_error)?;
            let text = snapshot(&tx)?;
            tx.commit().map_err(db_error)?;
            if let Action::Export { password } = action {
                let folder = downloads.ok_or("Folder Unduhan tidak ditemukan.")?;
                let path = folder.join(format!(
                    "Mas-Rudex-{}-{}.json",
                    time::OffsetDateTime::now_utc()
                        .format(time::macros::format_description!(
                            "[year][month][day]-[hour][minute][second]Z"
                        ))
                        .map_err(|_| WRITE_ERROR)?,
                    &Uuid::new_v4().simple().to_string()[..8]
                ));
                write_file(&path, &crate::security::export(&password, &text)?)?;
                Ok(json!(path.to_string_lossy()))
            } else {
                crate::security::save_local(&manual, key, &text)?;
                Ok(json!(manual.to_string_lossy()))
            }
        }
        Action::Remove {
            semester_id,
            course_id,
            expected,
            keep_tasks,
        } => remove(
            db,
            (dir, key),
            &semester_id,
            course_id.as_deref(),
            expected,
            keep_tasks,
        ),
        Action::Read { .. } | Action::ReadDeleted => {
            let path = match action {
                Action::ReadDeleted => dir.join(DELETED),
                Action::Read { previous: true } => previous,
                _ => manual,
            };
            crate::security::read_local(&path, key).map(Value::String)
        }
        Action::Preview { text } => {
            let data = decode(&text)?;
            let scratch = db::open(Path::new(":memory:"))?;
            replace(&scratch, &data)?;
            let active = db::list(&scratch)?
                .into_iter()
                .find(|s| s.state == "active")
                .map(|s| s.label);
            Ok(
                json!({"created":data.created_at,"active":active,"semesters":data.tables["semesters"].len(),
                "events":data.tables["academic_events"].len(),"courses":data.tables["courses"].len(),"meetings":data.tables["meetings"].len(),
                "tasks":data.tables["tasks"].len(),"turns":data.tables["study_turns"].len(),"reports":data.tables["reports"].len()}),
            )
        }
        Action::Restore { text } => {
            let data = decode(&text)?;
            let tx = db
                .transaction_with_behavior(TransactionBehavior::Immediate)
                .map_err(db_error)?;
            let before = snapshot(&tx)?;
            replace(&tx, &data)?;
            crate::security::save_local(&previous, key, &before)?;
            tx.commit().map_err(db_error)?;
            Ok(Value::Null)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn run(
        db: &mut Connection,
        dir: &Path,
        downloads: Option<&Path>,
        action: Action,
    ) -> Result<Value, String> {
        run_secure(None, db, dir, downloads, action)
    }

    #[cfg(windows)]
    #[test]
    fn trash_restore_and_reset() {
        let mut db = sample();
        let dir = std::env::temp_dir().join(Uuid::new_v4().to_string());
        fs::create_dir(&dir).unwrap();
        let count = |db: &Connection, name: &str| {
            db.query_row(&format!("SELECT count(*) FROM {name}"), [], |r| {
                r.get::<_, i64>(0)
            })
            .unwrap()
        };
        crate::tasks::board(
            &mut db,
            Some("s"),
            Some(crate::tasks::Change::Delete { id: "t".into() }),
        )
        .unwrap();
        assert_eq!(count(&db, "tasks"), 0);
        assert_eq!(count(&db, "bin_index"), 1);
        run(
            &mut db,
            &dir,
            None,
            Action::TrashItem {
                id: "t".into(),
                restore: true,
            },
        )
        .unwrap();
        for name in ["tasks", "study_turns", "reports", "checklist_items"] {
            assert_eq!(count(&db, name), 1);
        }
        run(&mut db, &dir, None, Action::Backup).unwrap();
        assert!(run(
            &mut db,
            &dir,
            None,
            Action::Reset {
                confirmation: "".into()
            }
        )
        .is_err());
        assert_eq!(count(&db, "tasks"), 1);
        assert_eq!(
            run(
                &mut db,
                &dir,
                None,
                Action::Reset {
                    confirmation: "HAPUS SEMUA".into()
                }
            )
            .unwrap(),
            json!([])
        );
        assert_eq!(count(&db, "semesters"), 0);
        assert_eq!(count(&db, "reminder_options"), 1);
        assert!(!dir.join(MANUAL).exists());
        fs::remove_dir(&dir).unwrap();
    }

    fn sample() -> Connection {
        let db = db::open(Path::new(":memory:")).unwrap();
        db.execute_batch("INSERT INTO semesters VALUES ('s','Genap','2027-03-01','2027-06-30','Asia/Makassar','active',0,0);
            INSERT INTO lecturers VALUES ('l','Dian',NULL,NULL,'Baris satu',0,0);
            INSERT INTO courses VALUES ('c','s','Struktur Data',NULL,'2A',3,0,0);
            INSERT INTO course_lecturers VALUES ('c','l');
            INSERT INTO rooms VALUES ('r','Lab 01',NULL,0,0);
            INSERT INTO meetings VALUES ('m','c','r','lab',NULL,'2027-03-02',unixepoch('2027-03-02'),unixepoch('2027-03-02')+3600,'scheduled',0,0);
            INSERT INTO tasks(id,title,course_id,status,due_at,created_at,updated_at) VALUES ('t','Laporan 📚','c','doing',4070908800,0,0);
            INSERT INTO checklist_items VALUES ('i','t','Uji',0,1,0,0);
            INSERT INTO study_turns VALUES(1,'t','Apa itu simpul?','Elemen daftar.',0,0);
            INSERT INTO reports VALUES('t','{\"fields\":[{\"label\":\"Isi\",\"text\":\"Contoh\"}],\"filename\":\"\",\"source\":\"\"}');
            UPDATE reminder_options SET class_min=20;").unwrap();
        reminders::sync(&db, reminders::now()).unwrap();
        db
    }

    #[test]
    fn deletion_rolls_back_if_backup_fails() {
        let mut db = sample();
        let missing = std::env::temp_dir().join(Uuid::new_v4().to_string());
        let preview = remove(&mut db, (&missing, None), "s", None, None, false).unwrap();
        let before = decode(&snapshot(&db).unwrap()).unwrap();
        assert!(remove(&mut db, (&missing, None), "s", None, Some(preview), false).is_err());
        assert_eq!(
            before.tables,
            decode(&snapshot(&db).unwrap()).unwrap().tables
        );
    }

    #[test]
    fn deletion_checks_scope_and_recovers() {
        let mut db = sample();
        let dir = std::env::temp_dir().join(Uuid::new_v4().to_string());
        db.execute("UPDATE meetings SET state='cancelled'", [])
            .unwrap();
        db.execute("UPDATE tasks SET estimate_minutes=75", [])
            .unwrap();
        assert!(remove(&mut db, (&dir, None), "s", Some("x"), None, true).is_err());
        let preview = remove(&mut db, (&dir, None), "s", Some("c"), None, true).unwrap();
        assert_eq!(preview["meetings"], 1);
        assert!(remove(&mut db, (&dir, None), "s", Some("c"), Some(json!({})), true).is_err());
        fs::create_dir(&dir).unwrap();
        remove(&mut db, (&dir, None), "s", Some("c"), Some(preview), true).unwrap();
        assert_eq!(
            db.query_row("SELECT status FROM tasks", [], |r| r.get::<_, String>(0))
                .unwrap(),
            "draft"
        );
        let backup = run(&mut db, &dir, None, Action::ReadDeleted).unwrap();
        run(
            &mut db,
            &dir,
            None,
            Action::Restore {
                text: backup.as_str().unwrap().into(),
            },
        )
        .unwrap();
        assert_eq!(
            db.query_row("SELECT estimate_minutes FROM tasks", [], |r| r
                .get::<_, i64>(0))
                .unwrap(),
            75
        );
        let semester = remove(&mut db, (&dir, None), "s", None, None, false).unwrap();
        assert_eq!(semester["reports"], 1);
        remove(&mut db, (&dir, None), "s", None, Some(semester), false).unwrap();
        for (table, n) in [
            ("semesters", 0),
            ("reports", 0),
            ("tasks", 0),
            ("lecturers", 1),
            ("rooms", 1),
        ] {
            assert_eq!(
                db.query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r
                    .get::<_, i64>(0))
                    .unwrap(),
                n
            );
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn calendar_roundtrip_and_legacy() {
        let db = sample();
        let semester = db::list(&db).unwrap().remove(0);
        db.execute(
            "INSERT INTO academic_events VALUES(?1,'UTS',?2,?2,0)",
            rusqlite::params![semester.id, semester.starts_on],
        )
        .unwrap();
        let mut copy = decode(&snapshot(&db).unwrap()).unwrap();
        let target = sample();
        replace(&target, &copy).unwrap();
        assert_eq!(db::events(&target, &semester).unwrap()[0].title, "UTS");
        copy.tables.get_mut("academic_events").unwrap()[0]
            .insert("ends_on".into(), json!("9999-12-31"));
        assert!(replace(&sample(), &copy).is_err());
        copy.tables.remove("academic_events");
        copy.format = "mas-rudex/4".into();
        let upgraded = decode(&serde_json::to_string(&copy).unwrap()).unwrap();
        assert!(upgraded.tables["academic_events"].is_empty());
    }
    #[test]
    fn cadangan_lama_tanpa_riwayat() {
        let mut legacy: Value = serde_json::from_str(&snapshot(&sample()).unwrap()).unwrap();
        legacy["tables"]["tasks"][0]
            .as_object_mut()
            .unwrap()
            .remove("estimate_minutes");
        legacy["tables"]
            .as_object_mut()
            .unwrap()
            .remove("academic_events");
        legacy["format"] = json!("mas-rudex/3");
        let upgraded = decode(&legacy.to_string()).unwrap();
        assert_eq!(upgraded.tables["tasks"][0]["estimate_minutes"], Value::Null);
        legacy["tables"].as_object_mut().unwrap().remove("reports");
        legacy["format"] = json!("mas-rudex/2");
        let v2 = decode(&legacy.to_string()).unwrap();
        assert!(v2.tables["reports"].is_empty());
        assert_eq!(v2.tables["study_turns"].len(), 1);
        legacy["format"] = json!("mas-rudex/1");
        legacy["tables"]
            .as_object_mut()
            .unwrap()
            .remove("study_turns");
        let data = decode(&legacy.to_string()).unwrap();
        assert!(data.tables["study_turns"].is_empty());
        replace(&sample(), &data).unwrap();
    }

    #[test]
    fn pulihkan_lalu_batalkan() {
        let dir = std::env::temp_dir().join(Uuid::new_v4().to_string());
        fs::create_dir(&dir).unwrap();
        let mut db = sample();
        let original = decode(&snapshot(&db).unwrap()).unwrap();
        let path = run(
            &mut db,
            &dir,
            Some(&dir),
            Action::Export {
                password: "kata sandi uji".into(),
            },
        )
        .unwrap();
        let encrypted = fs::read_to_string(path.as_str().unwrap()).unwrap();
        assert!(!encrypted.contains("Genap"));
        let text = crate::security::import("kata sandi uji", &encrypted).unwrap();
        db.execute("DELETE FROM tasks", []).unwrap();
        run(&mut db, &dir, None, Action::Backup).unwrap();
        run(&mut db, &dir, None, Action::Backup).unwrap();
        let preview = run(&mut db, &dir, None, Action::Preview { text: text.clone() }).unwrap();
        assert_eq!(preview["tasks"], 1);
        assert_eq!(preview["active"], "Genap");
        let before = decode(&snapshot(&db).unwrap()).unwrap();
        assert!(before.tables["tasks"].is_empty());
        run(&mut db, &dir, None, Action::Restore { text }).unwrap();
        assert_eq!(
            original.tables,
            decode(&snapshot(&db).unwrap()).unwrap().tables
        );
        let undo = run(&mut db, &dir, None, Action::Read { previous: true }).unwrap();
        run(
            &mut db,
            &dir,
            None,
            Action::Restore {
                text: undo.as_str().unwrap().into(),
            },
        )
        .unwrap();
        assert_eq!(
            before.tables,
            decode(&snapshot(&db).unwrap()).unwrap().tables
        );
        let manual = run(&mut db, &dir, None, Action::Read { previous: false }).unwrap();
        assert_eq!(
            before.tables,
            decode(manual.as_str().unwrap()).unwrap().tables
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn impor_gagal_tidak_mengubah_data() {
        let mut db = sample();
        let text = snapshot(&db).unwrap();
        let before = decode(&text).unwrap();
        let missing = std::env::temp_dir().join(Uuid::new_v4().to_string());
        let mut bad: Value = serde_json::from_str(&text).unwrap();
        bad["tables"]["checklist_items"][0]["task_id"] = json!("hilang");
        for input in [
            "{".into(),
            text.replace(FORMAT, "mas-rudex/99"),
            bad.to_string(),
            text.replace("2027-03-01", "2027-02-30"),
        ] {
            assert!(run(
                &mut db,
                &missing,
                None,
                Action::Preview {
                    text: input.clone()
                }
            )
            .is_err());
            assert_ne!(
                run(&mut db, &missing, None, Action::Restore { text: input }).unwrap_err(),
                WRITE_ERROR
            );
            assert_eq!(
                before.tables,
                decode(&snapshot(&db).unwrap()).unwrap().tables
            );
        }
        // Folder tidak ada. Kegagalan menyimpan salinan lama harus membatalkan transaksi.
        let empty = snapshot(&db::open(Path::new(":memory:")).unwrap()).unwrap();
        assert_eq!(
            run(&mut db, &missing, None, Action::Restore { text: empty }).unwrap_err(),
            WRITE_ERROR
        );
        assert_eq!(
            before.tables,
            decode(&snapshot(&db).unwrap()).unwrap().tables
        );
    }
}
