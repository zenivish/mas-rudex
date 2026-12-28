use super::{Alarm, Status};
use tauri::{
    plugin::{Builder, PluginHandle, TauriPlugin},
    Manager, Wry,
};

pub type Native = PluginHandle<Wry>;

pub fn init() -> TauriPlugin<Wry> {
    Builder::new("reminders")
        .setup(|app, api| {
            let native = api.register_android_plugin("id.masrudex.desktop", "ReminderPlugin")?;
            app.manage(native);
            Ok(())
        })
        .build()
}
pub fn schedule(native: &Native, plan: &[Alarm]) -> Status {
    native
        .run_mobile_plugin("schedule", serde_json::json!({"alarms":plan}))
        .unwrap_or_default()
}
pub async fn action(app: &tauri::AppHandle, action: &str) -> bool {
    app.state::<Native>()
        .run_mobile_plugin_async(action, ())
        .await
        .unwrap_or(false)
}
