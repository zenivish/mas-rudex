use crate::{
    db::{self, db_error, Event},
    reminders, schedule,
};
use rusqlite::{params, Connection, TransactionBehavior};
use serde::Deserialize;
use std::sync::Mutex;
use uuid::Uuid;

const STALE: &str = "Data sudah berubah. Buka ulang Agen AI dan susun rencana baru.";
const INVALID: &str = "Periksa langkah, tanggal, dan prioritas rencana.";
#[derive(Deserialize, Clone)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Step {
    Create {
        course: String,
        name: String,
        title: String,
        due: Option<i64>,
        minutes: Option<i64>,
        priority: String,
    },
    Update {
        id: String,
        course: String,
        name: String,
        title: String,
        old_due: Option<i64>,
        old_priority: String,
        due: Option<i64>,
        priority: String,
    },
    Event {
        data: Event,
    },
}

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
pub enum Request {
    Apply { steps: Vec<Step>, offset: i64 },
    Undo { token: String },
}

// The model never supplies reverse actions. Keep only the last desktop receipt.
enum Reverse {
    New(String, String, String, Option<i64>, Option<i64>, String),
    Edit(Step),
    Calendar(Event),
}
struct Receipt {
    token: String,
    semester: String,
    actions: Vec<Reverse>,
}
#[derive(Default)]
pub struct History(Mutex<Option<Receipt>>);
impl History {
    pub fn forget(&self) {
        if let Ok(mut state) = self.0.lock() {
            *state = None;
        }
    }
}

fn check(due: Option<i64>, priority: &str) -> Result<(), String> {
    if !matches!(priority, "low" | "normal" | "high")
        || due.is_some_and(|v| v % 60 != 0 || !(-62135596800..=253402300799).contains(&v))
    {
        return Err(INVALID.into());
    }
    Ok(())
}
fn course_matches(db: &Connection, semester: &str, course: &str, name: &str) -> Result<(), String> {
    let found:bool=db.query_row("SELECT EXISTS(SELECT 1 FROM courses WHERE id=?1 AND semester_id=?2 AND name || coalesce(' · ' || section,'')=?3)",params![course,semester,name],|r|r.get(0)).map_err(db_error)?;
    if !found {
        return Err(STALE.into());
    }
    Ok(())
}
fn change(db: &Connection, semester: &str, step: Step, undo: bool) -> Result<Step, String> {
    let Step::Update {
        id,
        course,
        name,
        title,
        old_due,
        old_priority,
        due,
        priority,
    } = step
    else {
        return Err(INVALID.into());
    };
    course_matches(db, semester, &course, &name)?;
    check(due, &priority)?;
    if (old_due == due && old_priority == priority) || (!undo && old_due != due && due.is_none()) {
        return Err(INVALID.into());
    }
    let n=db.execute("UPDATE tasks SET due_at=?1, priority=?2, updated_at=unixepoch()
      WHERE id=?3 AND course_id=?4 AND title=?5 AND due_at IS ?6 AND priority=?7 AND status NOT IN ('draft','submitted')",
      params![due,priority,id,course,title,old_due,old_priority]).map_err(db_error)?;
    if n != 1 {
        return Err(STALE.into());
    }
    Ok(Step::Update {
        id,
        course,
        name,
        title,
        old_due: due,
        old_priority: priority,
        due: old_due,
        priority: old_priority,
    })
}

pub fn execute(
    db: &mut Connection,
    history: &History,
    semester_id: String,
    request: Request,
) -> Result<Option<String>, String> {
    let mut state = history.0.lock().map_err(|_| STALE)?;
    let tx = db
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(db_error)?;
    let term = db::list(&tx)?
        .into_iter()
        .find(|s| s.id == semester_id && s.state == "active")
        .ok_or(STALE)?;
    let next = match request {
        Request::Apply { steps, offset } => {
            if !(1..=10).contains(&steps.len()) || offset != schedule::offset(&term) {
                return Err(INVALID.into());
            }
            let mut actions = Vec::new();
            let mut edited = std::collections::HashSet::new();
            for step in steps {
                actions.push(match step {
                    Step::Create{course,name,title,due,minutes,priority}=>{
                        course_matches(&tx,&term.id,&course,&name)?;
                        check(due,&priority)?;
                        if title.trim().is_empty()||title.trim()!=title||title.chars().count()>200||title.chars().any(char::is_control)||minutes.is_some_and(|v|!(1..=60000).contains(&v)){return Err(INVALID.into())}
                        let id=Uuid::new_v4().to_string();
                        let n=tx.execute("INSERT INTO tasks(id,course_id,title,due_at,estimate_minutes,priority,status,created_at,updated_at)
                            SELECT ?1,?2,?3,?4,?5,?6,'todo',unixepoch(),unixepoch()
                            WHERE NOT EXISTS(SELECT 1 FROM tasks WHERE course_id=?2 AND title=?3 COLLATE NOCASE AND status!='submitted')",
                            params![id,course,title,due,minutes,priority]).map_err(db_error)?;
                        if n!=1{return Err("Judul tugas aktif sudah ada di mata kuliah itu.".into())}
                        Reverse::New(id,course,title,due,minutes,priority)
                    }
                    Step::Update{ref id,..}=>{
                        if !edited.insert(id.clone()){return Err(INVALID.into())}
                        Reverse::Edit(change(&tx,&term.id,step,false)?)
                    }
                    Step::Event{data}=>{
                        data.validate(&term)?;
                        if data.title.chars().any(char::is_control)||data.title.trim()!=data.title{return Err(INVALID.into())}
                        tx.execute("INSERT INTO academic_events VALUES(?1,?2,?3,?4,?5)",params![term.id,data.title,data.starts_on,data.ends_on,data.holiday]).map_err(|_|"Kegiatan tidak bisa ditambahkan. Periksa duplikat kalender.")?;
                        Reverse::Calendar(data)
                    }
                });
            }
            Some(Receipt {
                token: Uuid::new_v4().to_string(),
                semester: term.id,
                actions,
            })
        }
        Request::Undo { token } => {
            let receipt = state
                .as_ref()
                .filter(|r| r.token == token && r.semester == term.id)
                .ok_or(STALE)?;
            for action in receipt.actions.iter().rev() {
                let n=match action {
                    Reverse::Calendar(e)=>tx.execute("DELETE FROM academic_events WHERE semester_id=?1 AND title=?2 AND starts_on=?3 AND ends_on=?4 AND holiday=?5",params![term.id,e.title,e.starts_on,e.ends_on,e.holiday]).map_err(db_error)?,
                    Reverse::Edit(step)=>{change(&tx,&term.id,step.clone(),true)?;1}
                    Reverse::New(id,course,title,due,minutes,priority)=>{
                        tx.execute("DELETE FROM tasks WHERE id=?1 AND course_id=?2 AND title=?3 AND due_at IS ?4 AND estimate_minutes IS ?5 AND priority=?6 AND status='todo'
                        AND requirements IS NULL AND description IS NULL AND work_type IS NULL AND submission_url IS NULL
                        AND NOT EXISTS(SELECT 1 FROM checklist_items WHERE task_id=?1)
                        AND NOT EXISTS(SELECT 1 FROM reports WHERE task_id=?1)
                        AND NOT EXISTS(SELECT 1 FROM study_turns WHERE task_id=?1)",params![id,course,title,due,minutes,priority]).map_err(db_error)?
                    }
                };
                if n != 1 {
                    return Err(STALE.into());
                }
            }
            None
        }
    };
    reminders::sync(&tx, reminders::now())?;
    tx.commit().map_err(db_error)?;
    let result = next.as_ref().map(|r| r.token.clone());
    *state = next;
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn apply_conflict_rollback_and_undo() {
        let mut db = db::open(std::path::Path::new(":memory:")).unwrap();
        db.execute_batch("INSERT INTO semesters VALUES('s','Genap','2027-03-01','2027-06-30','Asia/Jakarta','active',0,0);
        INSERT INTO courses VALUES('c','s','Java',NULL,NULL,3,0,0);
        INSERT INTO tasks(id,course_id,title,status,created_at,updated_at) VALUES('t','c','Awal','todo',0,0);").unwrap();
        let state = History::default();
        let apply = |course: &str| {
            serde_json::from_value(json!({"action":"apply","offset":25200,"steps":[
            {"kind":"create","course":"c","name":"Java","title":"Laporan","priority":"high"},
            {"kind":"event","data":{"title":"UAS","starts_on":"2027-06-01","ends_on":"2027-06-04","holiday":false}},
            {"kind":"update","course":course,"name":"Java","id":"t","title":"Awal","old_priority":"normal","old_due":null,"priority":"high","due":1805500800}
        ]})).unwrap()
        };
        let count = |db: &Connection| {
            db.query_row(
                "SELECT (SELECT count(*) FROM tasks)+(SELECT count(*) FROM academic_events)",
                [],
                |r| r.get::<_, i64>(0),
            )
            .unwrap()
        };
        assert!(execute(&mut db, &state, "s".into(), apply("wrong")).is_err());
        assert_eq!(count(&db), 1);
        let token = execute(&mut db, &state, "s".into(), apply("c"))
            .unwrap()
            .unwrap();
        let undo = || Request::Undo {
            token: token.clone(),
        };
        assert_eq!(count(&db), 3);
        db.execute(
            "UPDATE tasks SET description='edited' WHERE title='Laporan'",
            [],
        )
        .unwrap();
        assert!(execute(&mut db, &state, "s".into(), undo()).is_err());
        assert_eq!(count(&db), 3);
        db.execute(
            "UPDATE tasks SET description=NULL WHERE title='Laporan'",
            [],
        )
        .unwrap();
        execute(&mut db, &state, "s".into(), undo()).unwrap();
        assert_eq!(count(&db), 1);
        assert!(execute(&mut db, &state, "s".into(), undo()).is_err());
        assert_eq!(
            db.query_row(
                "SELECT priority FROM tasks WHERE id='t' AND due_at IS NULL",
                [],
                |r| r.get::<_, String>(0)
            )
            .unwrap(),
            "normal"
        );
    }
}
