mod academics;
mod ai;
#[cfg(windows)]
mod bin_data;
mod capture;
mod db;
mod lan;
mod notifications;
mod ocr;
#[cfg(windows)]
mod planner;
mod reminders;
mod report;
mod schedule;
mod security;
use security::Store;
use std::sync::Arc;
mod study;
mod tasks;
mod transfer;

use academics::{Semester, SemesterInput};
use rusqlite::Connection;
use tauri::{AppHandle, Manager};

async fn with_db<T: Send + 'static>(
    app: AppHandle,
    work: impl FnOnce(&mut Connection) -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let (value, changed) = app.state::<Arc<Store>>().run(work)?;
        if changed {
            app.state::<notifications::Worker>().refresh(false);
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
async fn agenda_data(app: AppHandle, semester_id: Option<String>) -> Result<db::Agenda, String> {
    with_db(app, move |db| db::agenda(db, semester_id.as_deref())).await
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
) -> Result<reminders::Options, String> {
    with_db(app, move |db| reminders::options(db, change)).await
}

#[tauri::command]
fn watch_alerts(
    worker: tauri::State<'_, notifications::Worker>,
    channel: tauri::ipc::Channel<notifications::Inbox>,
) {
    worker.watch(channel);
}

#[tauri::command]
async fn notification_status(app: AppHandle) -> notifications::Status {
    tauri::async_runtime::spawn_blocking(move || app.state::<notifications::Worker>().refresh(true))
        .await
        .unwrap_or_default()
}

#[tauri::command]
async fn test_notification(_app: AppHandle) -> bool {
    #[cfg(windows)]
    return tauri::async_runtime::spawn_blocking(notifications::windows::test)
        .await
        .unwrap_or(false);
    #[cfg(target_os = "android")]
    return notifications::android::action(&_app, "test").await;
    #[cfg(not(any(windows, target_os = "android")))]
    false
}

#[tauri::command]
async fn alarm_settings(_app: AppHandle) -> bool {
    #[cfg(target_os = "android")]
    return notifications::android::action(&_app, "settings").await;
    #[cfg(not(target_os = "android"))]
    false
}

#[tauri::command]
async fn local_sync(app: AppHandle, request: lan::Action) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<lan::Service>()
            .run(app.state::<Arc<Store>>().inner(), request)
    })
    .await
    .map_err(|_| "Sinkronisasi gagal.".to_string())?
}

#[cfg(target_os = "android")]
fn save_document(
    app: &AppHandle,
    name: &str,
    extension: &str,
    bytes: &[u8],
) -> Result<serde_json::Value, String> {
    use std::io::Write;
    use tauri_plugin_dialog::DialogExt;
    use tauri_plugin_fs::{FsExt, OpenOptions};
    let file_name = format!("{}-{}.{}", name, reminders::now(), extension);
    let target = app
        .dialog()
        .file()
        .set_file_name(&file_name)
        .add_filter(extension, &[extension])
        .blocking_save_file()
        .ok_or("Penyimpanan dibatalkan.")?;
    let mut options = OpenOptions::new();
    options.write(true).truncate(true);
    app.fs()
        .open(target, options)
        .and_then(|mut file| file.write_all(bytes))
        .map_err(|_| "Dokumen belum bisa ditulis ke lokasi pilihan.")?;
    Ok(serde_json::Value::String(file_name))
}

#[cfg(windows)]
#[tauri::command]
async fn agent_plan(
    app: AppHandle,
    semester_id: String,
    request: planner::Request,
) -> Result<Option<String>, String> {
    let handle = app.clone();
    with_db(app, move |db| {
        planner::execute(
            db,
            handle.state::<planner::History>().inner(),
            semester_id,
            request,
        )
    })
    .await
}

#[tauri::command]
async fn transfer_data(
    app: AppHandle,
    request: transfer::Action,
) -> Result<serde_json::Value, String> {
    let dir = app
        .path()
        .app_local_data_dir()
        .map_err(|_| "Folder data tidak tersedia.")?;
    #[cfg(target_os = "android")]
    if let transfer::Action::Export { password } = request {
        let handle = app.clone();
        return with_db(app, move |db| {
            let tx = db.transaction().map_err(db::db_error)?;
            let data = transfer::snapshot(&tx)?;
            tx.commit().map_err(db::db_error)?;
            save_document(
                &handle,
                "Mas-Rudex",
                "json",
                &security::export(&password, &data)?,
            )
        })
        .await;
    }
    let downloads = app.path().download_dir().ok();
    let handle = app.clone();
    with_db(app, move |db| {
        #[cfg(windows)]
        let invalidate = matches!(
            &request,
            transfer::Action::Reset { .. } | transfer::Action::Restore { .. }
        );
        let state = handle.state::<Arc<Store>>();
        let key = state
            .gate
            .lock()
            .map_err(|_| "Kunci tidak tersedia.")?
            .key()?
            .cloned();
        let result = transfer::run_secure(key.as_ref(), db, &dir, downloads.as_deref(), request);
        #[cfg(windows)]
        if invalidate && result.is_ok() {
            handle.state::<planner::History>().forget();
        }
        result
    })
    .await
}

#[tauri::command]
async fn ai_setup(app: AppHandle, request: ai::Action) -> Result<serde_json::Value, String> {
    let dir = app
        .path()
        .app_local_data_dir()
        .map_err(|_| "Folder aplikasi tidak tersedia.")?;
    tauri::async_runtime::spawn_blocking(move || ai::run(&dir, request))
        .await
        .map_err(|_| "Pengaturan AI belum bisa diproses.".to_string())?
}

#[tauri::command]
async fn read_scan(image: String) -> Result<Vec<(i32, i32, String)>, String> {
    tauri::async_runtime::spawn_blocking(move || ocr::read(&image))
        .await
        .map_err(|_| "OCR gagal berjalan.")?
}

#[tauri::command]
async fn save_capture(
    app: AppHandle,
    draft: capture::Draft,
    target: Option<String>,
    semester: Option<SemesterInput>,
    confirmed: bool,
) -> Result<capture::Report, String> {
    with_db(app, move |db| {
        capture::save(db, draft, target, semester, confirmed)
    })
    .await
}

#[tauri::command]
async fn study_task(
    app: AppHandle,
    id: String,
    request: study::Action,
) -> Result<Vec<study::Turn>, String> {
    let dir = app
        .path()
        .app_local_data_dir()
        .map_err(|_| "Folder aplikasi tidak tersedia.")?;
    with_db(app, move |db| study::run(db, &dir, &id, request)).await
}

#[tauri::command]
async fn report_task(
    app: AppHandle,
    id: String,
    request: report::Action,
) -> Result<serde_json::Value, String> {
    let dir = app
        .path()
        .app_local_data_dir()
        .map_err(|_| "Folder aplikasi tidak tersedia.")?;
    #[cfg(target_os = "android")]
    let handle = app.clone();
    let downloads = app.path().download_dir().ok();
    with_db(app, move |db| {
        #[cfg(target_os = "android")]
        if let report::Action::Export { ref data } = request {
            return save_document(&handle, "Laporan", "docx", &report::docx_bytes(data)?);
        }
        report::run(db, &dir, downloads.as_deref(), &id, request)
    })
    .await
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default();
    #[cfg(target_os = "android")]
    let builder = builder
        .plugin(notifications::android::init())
        .plugin(tauri_plugin_barcode_scanner::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init());
    builder
        .manage(lan::Service::default())
        .setup(|app| {
            let dir = app.path().app_local_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            let store = Arc::new(Store::new(dir).map_err(std::io::Error::other)?);
            app.manage(store.clone());
            #[cfg(windows)]
            app.manage(planner::History::default());
            app.manage(notifications::Worker::start(
                store,
                #[cfg(target_os = "android")]
                app.state::<notifications::android::Native>()
                    .inner()
                    .clone(),
            ));
            Ok(())
        })
        .invoke_handler({
            let handler: fn(tauri::ipc::Invoke) -> bool = tauri::generate_handler![
                security::app_lock,
                #[cfg(windows)]
                agent_plan,
                ai_setup,
                study_task,
                report_task,
                read_scan,
                save_capture,
                transfer_data,
                local_sync,
                list_semesters,
                unfinished,
                archive_semester,
                reminder_options,
                watch_alerts,
                notification_status,
                alarm_settings,
                test_notification,
                save_semester,
                agenda_data,
                academic_data,
                task_data,
                task_detail,
                activate_semester
            ];
            move |invoke: tauri::ipc::Invoke| {
                if invoke.message.command() != "app_lock"
                    && !invoke.message.webview_ref().state::<Arc<Store>>().allowed()
                {
                    invoke.resolver.reject("Aplikasi terkunci.");
                    return true;
                }
                handler(invoke)
            }
        })
        .run(tauri::generate_context!())
        .expect("Mas Rudex gagal dimulai");
}
