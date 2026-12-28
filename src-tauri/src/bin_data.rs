use crate::db::db_error;
use rusqlite::Connection;
use serde_json::{json, Value};

// Desktop only. Keep deleted items local, outside the portable academic backup.
const TABLES: [(&str, &str); 4] = [
    ("tasks", "id"),
    ("checklist_items", "task_id"),
    ("study_turns", "task_id"),
    ("reports", "task_id"),
];

pub fn init(db: &Connection) -> Result<(), String> {
    db.execute_batch("CREATE TABLE IF NOT EXISTS bin_index(id TEXT PRIMARY KEY, deleted INTEGER NOT NULL) STRICT;").map_err(db_error)?;
    for (name, _) in TABLES {
        db.execute_batch(&format!(
            "CREATE TABLE IF NOT EXISTS bin_{name} AS SELECT * FROM {name} WHERE 0"
        ))
        .map_err(db_error)?;
    }
    Ok(())
}

pub fn archive(db: &Connection, id: &str) -> Result<(), String> {
    init(db)?;
    db.execute("INSERT INTO bin_index VALUES(?1,unixepoch())", [id])
        .map_err(|_| "Versi tugas ini masih ada di Sampah. Periksa dulu sebelum menghapus lagi.")?;
    for (name, key) in TABLES {
        db.execute(
            &format!("INSERT INTO bin_{name} SELECT * FROM {name} WHERE {key}=?1"),
            [id],
        )
        .map_err(db_error)?;
    }
    Ok(())
}

pub fn list(db: &Connection) -> Result<Value, String> {
    init(db)?;
    let mut stmt=db.prepare("SELECT t.id,t.title,b.deleted FROM bin_index b JOIN bin_tasks t ON b.id=t.id ORDER BY b.deleted DESC").map_err(db_error)?;
    let items=stmt.query_map([],|r|Ok(json!({"id":r.get::<_,String>(0)?,"title":r.get::<_,String>(1)?,"deleted":r.get::<_,i64>(2)?}))).map_err(db_error)?.collect::<Result<Vec<_>,_>>().map_err(db_error)?;
    Ok(Value::Array(items))
}

pub fn take(db: &Connection, id: &str, restore: bool) -> Result<Value, String> {
    init(db)?;
    if db
        .execute("DELETE FROM bin_index WHERE id=?1", [id])
        .map_err(db_error)?
        != 1
    {
        return Err("Tugas sudah tidak ada di Sampah.".into());
    }
    if restore {
        db.execute("UPDATE bin_tasks SET course_id=NULL,status='draft',due_at=NULL,submitted_at=NULL WHERE id=?1 AND course_id IS NOT NULL AND NOT EXISTS(SELECT 1 FROM courses WHERE id=bin_tasks.course_id)",[id]).map_err(db_error)?;
        for sql in [
            "INSERT INTO tasks SELECT * FROM bin_tasks WHERE id=?1",
            "INSERT INTO checklist_items SELECT * FROM bin_checklist_items WHERE task_id=?1",
            "INSERT INTO reports SELECT * FROM bin_reports WHERE task_id=?1",
            "INSERT INTO study_turns(task_id,question,answer,checklist,created_at) SELECT task_id,question,answer,checklist,created_at FROM bin_study_turns WHERE task_id=?1 ORDER BY id"
        ] {
            db.execute(sql,[id]).map_err(|_|"Gagal memulihkan. Periksa apakah tugas sudah ada di daftar.")?;
        }
        crate::reminders::sync(db, crate::reminders::now())?;
    }
    for (name, key) in TABLES {
        db.execute(&format!("DELETE FROM bin_{name} WHERE {key}=?1"), [id])
            .map_err(db_error)?;
    }
    Ok(Value::Null)
}

pub fn clear(db: &Connection) -> Result<(), String> {
    init(db)?;
    for (name, _) in TABLES {
        db.execute(&format!("DELETE FROM bin_{name}"), [])
            .map_err(db_error)?;
    }
    db.execute("DELETE FROM bin_index", []).map_err(db_error)?;
    Ok(())
}
