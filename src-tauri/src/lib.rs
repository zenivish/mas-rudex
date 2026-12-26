mod academics;
mod db;
mod notifications;
mod reminders;
mod schedule;
mod tasks;

use academics::{Semester, SemesterInput};
use rusqlite::Connection;
use tauri::{AppHandle, Manager};

async fn with_db<T: Send + 'static>(
    app: AppHandle,
    work: impl FnOnce(&mut Connection) -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let dir = app
            .path()
            .app_local_data_dir()
            .map_err(|_| "Folder data lokal tidak tersedia.")?;
        std::fs::create_dir_all(&dir).map_err(|_| "Mas Rudex tidak dapat membuat folder data.")?;
        let mut conn = db::open(&dir.join("mas-rudex.sqlite3"))?;
        let value = work(&mut conn)?;
        if conn.total_changes() > 0 {
            app.state::<notifications::Worker>().wake();
        }
        Ok(value)
    })
    .await
    .map_err(|_| "Gagal membuka data. Coba mulai ulang aplikasi.".to_string())?
}

#[tauri::command]
async fn list_semesters(app: AppHandle) -> Result<Vec<Semester>, String> {
    with_db(app, |db| db::list(db)).await
}

#[tauri::command]
async fn save_semester(
    app: AppHandle,
    id: Option<String>,
    data: SemesterInput,
) -> Result<Vec<Semester>, String> {
    with_db(app, move |db| db::save(db, id, data)).await
}

#[tauri::command]
async fn activate_semester(app: AppHandle, id: String) -> Result<Vec<Semester>, String> {
    with_db(app, move |db| db::activate(db, id)).await
}

#[tauri::command]
async fn academic_data(
    app: AppHandle,
    semester_id: String,
    change: Option<db::Change>,
) -> Result<db::Reply, String> {
    with_db(app, move |db| db::academic_data(db, &semester_id, change)).await
}

#[tauri::command]
async fn task_detail(
    app: AppHandle,
    semester_id: Option<String>,
    id: String,
) -> Result<tasks::Task, String> {
    with_db(app, move |db| {
        tasks::detail(db, semester_id.as_deref(), &id)
    })
    .await
}

#[tauri::command]
async fn task_data(
    app: AppHandle,
    semester_id: Option<String>,
    change: Option<tasks::Change>,
) -> Result<tasks::Board, String> {
    with_db(app, move |db| {
        tasks::board(db, semester_id.as_deref(), change)
    })
    .await
}

#[tauri::command]
async fn unfinished(app: AppHandle, id: String) -> Result<i64, String> {
    with_db(app, move |db| db::unfinished(db, &id)).await
}

#[tauri::command]
async fn archive_semester(
    app: AppHandle,
    id: String,
    expected: i64,
) -> Result<Vec<Semester>, String> {
    with_db(app, move |db| db::archive(db, &id, expected)).await
}

#[tauri::command]
async fn reminder_options(
    app: AppHandle,
    change: Option<reminders::Options>,
) -> Result<(reminders::Options, bool), String> {
    with_db(app, move |db| {
        Ok((reminders::options(db, change)?, notifications::available()))
    })
    .await
}

#[tauri::command]
fn take_alerts(worker: tauri::State<'_, notifications::Worker>) -> notifications::Inbox {
    worker.take()
}

#[tauri::command]
async fn test_notification() -> bool {
    tauri::async_runtime::spawn_blocking(|| notifications::show("Pengingat Mas Rudex aktif."))
        .await
        .unwrap_or(false)
}

pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let dir = app.path().app_local_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            app.manage(notifications::Worker::start(dir.join("mas-rudex.sqlite3")));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            list_semesters,
            unfinished,
            archive_semester,
            reminder_options,
            take_alerts,
            test_notification,
            save_semester,
            academic_data,
            task_data,
            task_detail,
            activate_semester
        ])
        .run(tauri::generate_context!())
        .expect("Mas Rudex gagal dimulai");
}
