use super::*;

#[test]
fn sqlite_has_wal_memory_fix() {
    // RUSTSEC-2026-0459
    assert!(rusqlite::version_number() >= 3_054_000);
}

fn sample(name: &str) -> SemesterInput {
    SemesterInput {
        label: name.to_owned(),
        starts_on: "2027-02-01".into(),
        ends_on: "2027-06-30".into(),
        time_zone: "Asia/Jakarta".into(),
    }
}

#[test]
fn agenda_reads_one_snapshot_without_writer_lock() {
    let path = std::env::temp_dir().join(format!("masrudex-test-{}.sqlite3", Uuid::new_v4()));
    {
        let mut writer = open(&path).unwrap();
        assert!(agenda(&mut writer, None).unwrap().academic.is_none());
        let id = save(&mut writer, None, sample("Genap")).unwrap()[0]
            .id
            .clone();
        let tx = writer
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .unwrap();
        let mut reader = open(&path).unwrap();
        assert!(agenda(&mut reader, None).is_err());
        let snapshot = agenda(&mut reader, Some(&id)).unwrap();
        assert!(snapshot.academic.is_some());
        assert_eq!(snapshot.offset_seconds, 7 * 3600);
        assert_eq!(reader.total_changes(), 0);
        tx.rollback().unwrap();
    }
    std::fs::remove_file(path).unwrap();
}

#[test]
fn semester_survives_reopening_an_actual_file() {
    let path = std::env::temp_dir().join(format!("masrudex-test-{}.sqlite3", Uuid::new_v4()));
    let saved = save(&mut open(&path).unwrap(), None, sample(" Genap ")).unwrap();
    let restored = list(&open(&path).unwrap()).unwrap();
    std::fs::remove_file(path).unwrap();
    assert_eq!(restored.len(), 1);
    assert_eq!(restored[0].id, saved[0].id);
    assert_eq!(restored[0].label, "Genap");
    assert_eq!(restored[0].state, "active");
    assert_eq!(restored[0].starts_on, "2027-02-01");
    assert_eq!(restored[0].ends_on, "2027-06-30");
    assert_eq!(restored[0].time_zone, "Asia/Jakarta");
}

#[test]
fn bad_migration_rolls_back_every_statement_and_version() {
    let mut db = Connection::open_in_memory().unwrap();
    assert!(migrate(&mut db, &[MIGRATIONS[0], "INVALID SQL"]).is_err());
    assert_eq!(
        db.query_row("PRAGMA user_version", [], |r| r.get::<_, i32>(0))
            .unwrap(),
        0
    );
    assert!(db.prepare("SELECT * FROM semesters").is_err());
    migrate(&mut db, MIGRATIONS).unwrap();
    db.pragma_update(None, "user_version", 99).unwrap();
    assert!(migrate(&mut db, MIGRATIONS).is_err());
}

#[test]
fn validates_input_before_writing() {
    let mut db = open(Path::new(":memory:")).unwrap();
    for invalid in ["2027-01-31", "2027-02-29", "01-03-2027"] {
        let mut input = sample("A");
        input.ends_on = invalid.into();
        assert!(save(&mut db, None, input).is_err());
    }
    assert!(save(&mut db, None, sample("  ")).is_err());
    let mut data = sample("A");
    data.time_zone = "ABC".into();
    assert!(save(&mut db, None, data).is_err());
    assert!(list(&db).unwrap().is_empty());
}

#[test]
fn edit_and_activate_are_atomic() {
    let mut db = open(Path::new(":memory:")).unwrap();
    let first = save(&mut db, None, sample("Satu")).unwrap()[0].id.clone();
    assert!(save(&mut db, None, sample(" SATU ")).is_err());
    let second = save(&mut db, None, sample("Dua")).unwrap()[1].id.clone();
    assert!(save(&mut db, Some(first.clone()), sample("Dua")).is_err());
    assert!(activate(&mut db, "unknown".into()).is_err());
    assert_eq!(list(&db).unwrap()[0].id, first);
    save(&mut db, Some(second.clone()), sample("Genap")).unwrap();
    let rows = activate(&mut db, second).unwrap();
    assert_eq!(rows[0].label, "Genap");
    assert_eq!(rows[1].state, "planned");
    assert!(db
        .execute("UPDATE semesters SET state='active'", [])
        .is_err());
    assert!(db
        .execute("INSERT INTO course_lecturers VALUES ('x','y')", [])
        .is_err());
}

#[test]
fn kelas_berurutan_tidak_bentrok() {
    assert!(!schedule::overlaps(8, 10, 10, 12));
    assert!(schedule::overlaps(8, 10, 9, 11));
    assert!(schedule::overlaps(8, 12, 9, 10));
    assert!(schedule::overlaps(8, 10, 8, 10));
}

#[test]
fn upgrade_v01_and_manage_a_weekly_class() {
    use Change::*;
    let mut db = Connection::open_in_memory().unwrap();
    db.pragma_update(None, "foreign_keys", true).unwrap();
    migrate(&mut db, &MIGRATIONS[..1]).unwrap();
    let mut semester = sample("Genap");
    semester.time_zone = "Asia/Jayapura".into();
    let id = save(&mut db, None, semester).unwrap()[0].id.clone();
    migrate(&mut db, MIGRATIONS).unwrap();
    assert_eq!(list(&db).unwrap()[0].id, id);
    let mut change = |action| academic_data(&mut db, &id, Some(action));
    let Reply::Data(d) = change(Lecturer {
        data: crate::academics::Lecturer {
            id: None,
            name: "Dewi".into(),
            email: None,
            phone: None,
            notes: None,
        },
    })
    .unwrap() else {
        panic!()
    };
    let teacher = d.lecturers[0].id.clone().unwrap();
    let Reply::Data(d) = change(Room {
        data: crate::academics::Room {
            id: None,
            name: "Lab 2".into(),
            building: None,
        },
    })
    .unwrap() else {
        panic!()
    };
    let room = d.rooms[0].id.clone().unwrap();
    let Reply::Data(d) = change(Course {
        data: crate::academics::Course {
            id: None,
            name: "Struktur Data".into(),
            section: None,
            credits: Some(3),
            code: None,
            lecturer_ids: vec![teacher.clone()],
        },
    })
    .unwrap() else {
        panic!()
    };
    let course = d.courses[0].id.clone().unwrap();
    let mut plan = Plan {
        id: None,
        course_id: course.clone(),
        room_id: None,
        kind: "lab".into(),
        day: "2027-03-08".into(),
        start: "08:00".into(),
        end: "10:00".into(),
        repeat_until: Some("2027-03-22".into()),
    };
    let meeting = |data: Plan| Meeting {
        data,
        confirmed: false,
    };
    let Reply::Data(d) = change(meeting(plan.clone())).unwrap() else {
        panic!()
    };
    assert_eq!(d.meetings.len(), 3);
    assert_eq!(d.meetings[0].plan.start, "08:00");
    assert!(
        matches!(change(meeting(plan.clone())).unwrap(),Reply::Warning{conflicts} if conflicts.len()==3)
    );
    let mut moved = d.meetings[1].plan.clone();
    moved.day = "2027-03-16".into();
    moved.room_id = Some(room.clone());
    let Reply::Data(d) = change(meeting(moved)).unwrap() else {
        panic!()
    };
    assert_eq!(d.meetings.len(), 3);
    assert_eq!(d.meetings[1].slot_date, "2027-03-15");
    assert_eq!(d.meetings[1].plan.day, "2027-03-16");
    assert_eq!(d.meetings[2].plan.day, "2027-03-22");
    assert!(d.meetings[2].plan.room_id.is_none());
    assert!(change(RemoveRoom { id: room })
        .unwrap_err()
        .contains("Struktur Data"));
    assert!(change(RemoveCourse { id: course }).is_err());
    assert!(change(RemoveLecturer { id: teacher })
        .unwrap_err()
        .contains("Genap"));
    change(Cancel {
        id: d.meetings[0].plan.id.clone().unwrap(),
    })
    .unwrap();
    plan.repeat_until = None;
    assert!(matches!(change(meeting(plan.clone())), Ok(Reply::Data(_))));
    assert!(matches!(
        change(Meeting {
            data: plan.clone(),
            confirmed: true
        }),
        Ok(Reply::Data(_))
    ));
    plan.day = "2027-09-01".into();
    assert!(change(meeting(plan)).is_err());
    assert!(save(&mut db, Some(id.clone()), sample("Ganti zona")).is_err());
    let mut short = sample("Pendek");
    short.time_zone = "Asia/Jayapura".into();
    short.ends_on = "2027-02-28".into();
    assert!(save(&mut db, Some(id.clone()), short).is_err());
    let second = save(&mut db, None, sample("Lain")).unwrap()[1].id.clone();
    activate(&mut db, second.clone()).unwrap();
    assert!(academic_data(&mut db, &id, None).is_err());
    let Reply::Data(d) = academic_data(&mut db, &second, None).unwrap() else {
        panic!()
    };
    assert!(d.meetings.is_empty() && d.courses.is_empty());
    assert_eq!(d.lecturers.len(), 1);
}

#[test]
fn draf_tanpa_semester_bisa_dibuka_lagi() {
    use crate::tasks::{board, detail, Change, Item, Task};
    let path = std::env::temp_dir().join(format!("mas-rudex-{}.sqlite3", Uuid::new_v4()));
    let mut db = open(&path).unwrap();
    let change = |data| {
        Some(Change::Save {
            data: Box::new(data),
        })
    };
    let mut task = Task {
        id: None,
        estimate_minutes: None,
        title: "  Laporan linked list  ".into(),
        course_id: None,
        due_at: None,
        requirements: None,
        description: None,
        submission_url: None,
        work_type: None,
        priority: "normal".into(),
        status: "draft".into(),
        submitted_at: None,
        checklist: vec![],
    };
    task.due_at = Some(1_800_000_000);
    assert!(board(&mut db, None, change(task.clone())).is_err());
    task.due_at = None;
    board(&mut db, None, change(task)).unwrap();
    drop(db);
    let mut db = open(&path).unwrap();
    let key = board(&mut db, None, None).unwrap().tasks.remove(0).id;
    let mut draft = detail(&mut db, None, &key).unwrap();
    assert_eq!(draft.title, "Laporan linked list");
    assert!(draft.course_id.is_none() && draft.due_at.is_none());
    draft.status = "doing".into();
    assert!(board(&mut db, None, change(draft.clone())).is_err());
    let id = save(&mut db, None, sample("Genap")).unwrap()[0].id.clone();
    db.execute("INSERT INTO courses(id,name,semester_id,created_at,updated_at) VALUES('ti','Struktur Data',?1,0,0)",[&id]).unwrap();
    let mut edit = |task| board(&mut db, Some(&id), change(task));
    draft.course_id = Some("ti".into());
    draft.due_at = Some(1_800_000_000);
    draft.checklist = ["Tulis", "Uji", "Kirim"]
        .into_iter()
        .map(|name| Item {
            id: None,
            label: name.into(),
            is_done: false,
        })
        .collect();
    draft.requirements = Some("Dokumen PDF".into());
    let brief = edit(draft).unwrap().tasks.remove(0);
    assert_eq!((brief.steps, brief.done), (3, 0));
    let mut work = detail(&mut db, Some(&id), &key).unwrap();
    assert_eq!(work.requirements.as_deref(), Some("Dokumen PDF"));
    work.checklist.remove(1);
    for item in &mut work.checklist {
        item.is_done = true;
    }
    let brief = board(&mut db, Some(&id), change(work))
        .unwrap()
        .tasks
        .remove(0);
    assert_eq!((brief.steps, brief.done), (2, 2));
    let mut work = detail(&mut db, Some(&id), &key).unwrap();
    assert_eq!(work.checklist[1].label, "Kirim");
    assert!(work.checklist.iter().all(|i| i.is_done));
    assert_eq!(work.status, "doing");
    assert_eq!(work.submitted_at, None);
    let mut invalid = work.clone();
    invalid.title = "Gagal".into();
    invalid.checklist[0].label = " ".into();
    assert!(board(&mut db, Some(&id), change(invalid)).is_err());
    assert_eq!(
        board(&mut db, Some(&id), None).unwrap().tasks[0].title,
        "Laporan linked list"
    );
    let mut other = sample("Genap");
    other.time_zone = "Asia/Jayapura".into();
    assert!(save(&mut db, Some(id.clone()), other).is_err());
    assert!(academic_data(
        &mut db,
        &id,
        Some(super::Change::RemoveCourse { id: "ti".into() })
    )
    .is_err());
    work.status = "submitted".into();
    board(&mut db, Some(&id), change(work)).unwrap();
    let mut sent = detail(&mut db, Some(&id), &key).unwrap();
    assert!(sent.submitted_at.is_some());
    sent.status = "review".into();
    board(&mut db, Some(&id), change(sent)).unwrap();
    let reopened = detail(&mut db, Some(&id), &key).unwrap();
    assert!(reopened.submitted_at.is_none());
    assert!(detail(&mut db, None, &key).is_err());
    let delete = Some(Change::Delete {
        id: reopened.id.unwrap(),
    });
    assert!(board(&mut db, Some(&id), delete).unwrap().tasks.is_empty());
    assert_eq!(
        db.query_row("SELECT count(*) FROM checklist_items", [], |r| r
            .get::<_, i64>(0))
            .unwrap(),
        0
    );
    drop(db);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn upgrade_v02_ke_v03() {
    let mut db = Connection::open_in_memory().unwrap();
    migrate(&mut db, &MIGRATIONS[..2]).unwrap();
    let id = save(&mut db, None, sample("Lama")).unwrap()[0].id.clone();
    migrate(&mut db, MIGRATIONS).unwrap();
    assert!(crate::tasks::board(&mut db, Some(&id), None)
        .unwrap()
        .tasks
        .is_empty());
}

#[test]
fn hitung_waktu_pengingat() {
    use crate::reminders::fire_at;
    let kelas = 8 * 3600;
    assert_eq!(fire_at(kelas, 15), 7 * 3600 + 45 * 60);
    assert_eq!(fire_at(kelas, 0), kelas);
}

#[test]
fn pengingat_mengikuti_perubahan_dan_arsip() {
    use crate::reminders::{options, sync, tick, Options};
    let mut db = Connection::open_in_memory().unwrap();
    db.pragma_update(None, "foreign_keys", true).unwrap();
    migrate(&mut db, &MIGRATIONS[..3]).unwrap();
    let sem = save(&mut db, None, sample("Genap")).unwrap()[0].id.clone();
    db.execute(
        "INSERT INTO courses(id,semester_id,name,created_at,updated_at)
        VALUES('c',?1,'Struktur Data',0,0)",
        [&sem],
    )
    .unwrap();
    let friday = time::OffsetDateTime::parse(
        "2099-03-06T20:00:00+07:00",
        &time::format_description::well_known::Rfc3339,
    )
    .unwrap()
    .unix_timestamp();
    let start = friday - 3 * 86400;
    db.execute(
        "INSERT INTO tasks(id,title,course_id,status,due_at,created_at,updated_at)
        VALUES('t','Laporan','c','ready',?1,0,0),('d','Draf','c','draft',?1,0,0),
        ('n','Tanpa tenggat','c','todo',NULL,0,0)",
        [friday],
    )
    .unwrap();
    migrate(&mut db, MIGRATIONS).unwrap();
    let pending = |db: &Connection| {
        db.query_row(
            "SELECT count(*) FROM reminders WHERE state='pending'",
            [],
            |r| r.get::<_, i64>(0),
        )
        .unwrap()
    };
    assert_eq!(pending(&db), 2);
    let plan = crate::reminders::schedule(&db, start).unwrap();
    assert_eq!(plan.len(), 2);
    assert_eq!(plan[0].at, friday - 86400);
    assert!(plan[0].text.contains("20:00 WIB"));
    assert_eq!(
        crate::reminders::schedule(&db, friday - 86400).unwrap(),
        plan[1..]
    );
    assert_eq!(tick(&mut db, start, true).unwrap().1, Some(friday - 86400));
    db.execute("INSERT INTO tasks(id,title,course_id,status,due_at,created_at,updated_at) VALUES('b','Kuis','c','ready',?1,0,0)",[friday]).unwrap();
    sync(&db, start).unwrap();
    let together = crate::reminders::schedule(&db, start).unwrap();
    assert_eq!(together.len(), 2);
    assert!(together[0].text.starts_with("2 pengingat"));
    db.execute("DELETE FROM tasks WHERE id='b'", []).unwrap();
    assert_eq!(crate::reminders::schedule(&db, start).unwrap(), plan);
    let (batch, next) = tick(&mut db, friday - 86400, false).unwrap();
    assert_eq!(batch.alerts.len(), 1);
    assert!(batch.alerts[0].contains("20:00 WIB"));
    assert_eq!(next, Some(friday - 3600));
    sync(&db, start).unwrap();
    assert!(tick(&mut db, friday - 86400, false)
        .unwrap()
        .0
        .alerts
        .is_empty());
    let monday = friday + 3 * 86400;
    db.execute("UPDATE tasks SET due_at=?1 WHERE id='t'", [monday])
        .unwrap();
    sync(&db, friday - 86400).unwrap();
    assert_eq!(
        tick(&mut db, friday - 3600, false).unwrap().1,
        Some(monday - 86400)
    );
    db.execute(
        "UPDATE tasks SET status='submitted',submitted_at=?1 WHERE id='t'",
        [friday],
    )
    .unwrap();
    sync(&db, friday).unwrap();
    assert!(crate::reminders::schedule(&db, friday).unwrap().is_empty());
    assert_eq!(pending(&db), 0);
    db.execute(
        "UPDATE tasks SET status='doing',submitted_at=NULL WHERE id='t'",
        [],
    )
    .unwrap();
    sync(&db, friday).unwrap();
    assert_eq!(pending(&db), 2);
    assert!(archive(&mut db, &sem, 0).is_err());
    let archived = archive(&mut db, &sem, 3).unwrap();
    assert_eq!(archived[0].state, "archived");
    assert!(crate::tasks::detail(&mut db, Some(&sem), "t").is_err());
    assert_eq!(pending(&db), 0);
    activate(&mut db, sem.clone()).unwrap();
    assert_eq!(pending(&db), 2);
    let (missed, next) = tick(&mut db, monday - 3601, true).unwrap();
    assert_eq!(missed.missed, 1);
    assert_eq!(next, Some(monday - 3600));
    assert_eq!(tick(&mut db, monday - 3500, false).unwrap().0.missed, 1);
    assert_eq!(tick(&mut db, monday, true).unwrap().0.missed, 0);

    db.execute("INSERT INTO meetings(id,course_id,kind,slot_date,starts_at,ends_at,state,created_at,updated_at)
      VALUES('m','c','lecture','2099-03-09',?1,?1+3600,'scheduled',0,0)",[monday]).unwrap();
    sync(&db, friday).unwrap();
    assert_eq!(pending(&db), 1);
    db.execute("UPDATE meetings SET state='cancelled'", [])
        .unwrap();
    sync(&db, friday).unwrap();
    assert_eq!(pending(&db), 0);
    db.execute("UPDATE meetings SET state='scheduled'", [])
        .unwrap();
    options(
        &mut db,
        Some(Options {
            task_min: None,
            second_min: None,
            class_min: Some(10),
        }),
    )
    .unwrap();
    db.execute(
        "INSERT INTO rooms(id,name,created_at,updated_at) VALUES('r','Lab 2',0,0)",
        [],
    )
    .unwrap();
    db.execute("UPDATE meetings SET room_id='r'", []).unwrap();
    sync(&db, friday).unwrap();
    let due = tick(&mut db, monday - 600, false).unwrap().0;
    assert_eq!(due.alerts.len(), 1);
    assert!(due.alerts[0].contains("Lab 2"));
    db.execute("UPDATE rooms SET name='Lab 3'", []).unwrap();
    sync(&db, friday).unwrap();
    assert_eq!(pending(&db), 0);
    crate::tasks::board(
        &mut db,
        Some(&sem),
        Some(crate::tasks::Change::Delete { id: "t".into() }),
    )
    .unwrap();
    // Penghapusan tugas tidak membuang riwayat pengingat kelas 15 dan 10 menit.
    let count = |sql| db.query_row(sql, [], |r| r.get::<_, i64>(0)).unwrap();
    assert_eq!(
        count("SELECT count(*) FROM reminders WHERE task_id IS NOT NULL"),
        0
    );
    assert_eq!(count("SELECT count(*) FROM reminders WHERE meeting_id='m' AND lead_min=15 AND state='cancelled'"),1);
    assert_eq!(
        count(
            "SELECT count(*) FROM reminders WHERE meeting_id='m' AND lead_min=10 AND state='sent'"
        ),
        1
    );
}

#[test]
fn ringkasan_menghitung_langkah_per_tugas() {
    use crate::tasks::{board, detail};
    let mut db = open(Path::new(":memory:")).unwrap();
    db.execute_batch(
        "INSERT INTO tasks(id,title,status,description,created_at,updated_at) VALUES
            ('a','Laporan','draft','Catatan panjang',0,0),
            ('b','Presentasi','draft',NULL,0,0);
         INSERT INTO checklist_items VALUES
            ('i1','a','Tulis',0,1,0,0),
            ('i2','a','Kirim',1,0,0,0);",
    )
    .unwrap();

    let tasks = board(&mut db, None, None).unwrap().tasks;
    assert_eq!(tasks.len(), 2);
    assert_eq!((tasks[0].done, tasks[0].steps), (1, 2));
    assert_eq!((tasks[1].done, tasks[1].steps), (0, 0));

    let task = detail(&mut db, None, &tasks[0].id).unwrap();
    assert_eq!(task.description.as_deref(), Some("Catatan panjang"));
    assert_eq!(task.checklist[1].label, "Kirim");
    assert!(detail(&mut db, None, "hilang").is_err());
}

#[test]
fn upgrade_v07_ke_v08_menjaga_tugas() {
    let mut db = Connection::open_in_memory().unwrap();
    migrate(&mut db, &MIGRATIONS[..4]).unwrap();
    db.execute_batch(
        "INSERT INTO tasks(id,title,status,created_at,updated_at)
        VALUES('t','Latihan pointer','draft',0,0);
        INSERT INTO checklist_items VALUES('i','t','Uji',0,1,0,0);",
    )
    .unwrap();
    migrate(&mut db, MIGRATIONS).unwrap();
    migrate(&mut db, MIGRATIONS).unwrap();
    let saved: (String, bool) = db
        .query_row(
            "SELECT title,is_done FROM tasks JOIN checklist_items ON tasks.id=task_id",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!(saved, ("Latihan pointer".into(), true));
    assert!(db.prepare("SELECT * FROM study_turns").is_ok());
}

#[test]
fn upgrade_v08_ke_v09_mempertahankan_riwayat() {
    let mut db = Connection::open_in_memory().unwrap();
    migrate(&mut db, &MIGRATIONS[..5]).unwrap();
    db.execute_batch(
        "INSERT INTO tasks(id,title,status,created_at,updated_at) VALUES('t','Latihan','draft',0,0);
         INSERT INTO study_turns VALUES(1,'t','Apa itu node?','Simpul',0,0);",
    )
    .unwrap();
    migrate(&mut db, MIGRATIONS).unwrap();
    let answer: String = db
        .query_row(
            "SELECT answer FROM study_turns WHERE task_id='t'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(answer, "Simpul");
    assert!(db.prepare("SELECT content FROM reports").is_ok());
}

#[test]
fn upgrade_v010_preserves_deadlines_and_checklist() {
    let mut db = Connection::open_in_memory().unwrap();
    migrate(&mut db, &MIGRATIONS[..6]).unwrap();
    db.execute_batch("INSERT INTO semesters VALUES ('s','Genap','2027-03-01','2027-06-30','Asia/Makassar','active',0,0);
        INSERT INTO courses VALUES ('c','s','Algoritma',NULL,'2A',3,0,0);
        INSERT INTO tasks(id,course_id,title,status,due_at,created_at,updated_at) VALUES ('t','c','Kuis','doing',4070908800,0,0);
        INSERT INTO checklist_items VALUES ('i','t','Cek',0,1,0,0);").unwrap();
    migrate(&mut db, MIGRATIONS).unwrap();
    let task = crate::tasks::detail(&mut db, Some("s"), "t").unwrap();
    assert_eq!(task.due_at, Some(4070908800));
    assert!(task.estimate_minutes.is_none());
    assert!(task.checklist[0].is_done);
}

#[test]
fn edit_event_checks_dates_duplicates_and_stale_changes() {
    let mut db = Connection::open_in_memory().unwrap();
    migrate(&mut db, MIGRATIONS).unwrap();
    let id = save(&mut db, None, sample("Genap")).unwrap()[0].id.clone();
    let event = |name: &str| Event {
        title: name.into(),
        starts_on: "2027-02-05".into(),
        ends_on: "2027-02-07".into(),
        holiday: false,
    };
    let mut apply =
        |data, original| academic_data(&mut db, &id, Some(Change::SaveEvent { data, original }));
    assert!(apply(event("UTS"), None).is_ok());
    assert!(apply(event("UTS"), None).is_err());
    assert!(apply(
        Event {
            ends_on: "2028-01-01".into(),
            ..event("UAS")
        },
        Some(event("UTS"))
    )
    .is_err());
    assert!(apply(
        Event {
            holiday: true,
            ..event("Libur")
        },
        Some(event("UTS"))
    )
    .is_ok());
    assert!(apply(event("UAS"), Some(event("UTS"))).is_err());
    let rows = events(&db, &list(&db).unwrap()[0]).unwrap();
    assert_eq!(rows.len(), 1);
    assert!(rows[0].holiday);
}
