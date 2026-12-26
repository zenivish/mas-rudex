use crate::{db, reminders};
use std::{
    path::PathBuf,
    sync::{mpsc, Arc, Mutex},
    time::Duration,
};

#[cfg(windows)]
fn notifier() -> Option<windows::UI::Notifications::ToastNotifier> {
    use windows::UI::Notifications::{NotificationSetting, ToastNotificationManager};
    let notifier =
        ToastNotificationManager::CreateToastNotifierWithId(&"id.masrudex.desktop".into()).ok()?;
    (notifier.Setting().ok()? == NotificationSetting::Enabled).then_some(notifier)
}

#[cfg(windows)]
pub fn available() -> bool {
    notifier().is_some()
}

#[cfg(windows)]
pub fn show(text: &str) -> bool {
    use windows::{Data::Xml::Dom::XmlDocument, UI::Notifications::ToastNotification};
    let Some(sender) = notifier() else {
        return false;
    };
    let Ok(xml) = XmlDocument::new() else {
        return false;
    };
    let body = text
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    let content = format!(
        r#"<toast><visual><binding template="ToastGeneric"><text>Mas Rudex</text><text>{body}</text></binding></visual></toast>"#
    );
    xml.LoadXml(&content.into())
        .and_then(|_| ToastNotification::CreateToastNotification(&xml))
        .and_then(|toast| sender.Show(&toast))
        .is_ok()
}

#[cfg(not(windows))]
pub fn available() -> bool {
    false
}
#[cfg(not(windows))]
pub fn show(_: &str) -> bool {
    false
}

#[derive(Default, serde::Serialize)]
pub struct Inbox {
    missed: usize,
    alerts: Vec<String>,
    error: Option<String>,
}

pub struct Worker {
    wake: mpsc::SyncSender<()>,
    inbox: Arc<Mutex<Inbox>>,
}

impl Worker {
    pub fn take(&self) -> Inbox {
        std::mem::take(&mut *self.inbox.lock().unwrap())
    }
    pub fn wake(&self) {
        let _ = self.wake.try_send(());
    }
    pub fn start(path: PathBuf) -> Self {
        let (wake, rx) = mpsc::sync_channel(1);
        let inbox = Arc::new(Mutex::new(Inbox::default()));
        let messages = inbox.clone();
        std::thread::spawn(move || {
            let mut conn = None;
            let mut starting = true;
            loop {
                let tick = (|| {
                    if conn.is_none() {
                        conn = Some(db::open(&path)?);
                    }
                    reminders::tick(conn.as_mut().unwrap(), reminders::now(), starting)
                })();
                let mut wait = 30;
                match tick {
                    Ok((batch, next)) => {
                        starting = false;
                        if !batch.alerts.is_empty() {
                            let text = if batch.alerts.len() == 1 {
                                batch.alerts[0].clone()
                            } else {
                                format!(
                                    "{} pengingat baru. Buka Mas Rudex untuk melihat semuanya.",
                                    batch.alerts.len()
                                )
                            };
                            show(&text);
                        }
                        let mut inbox = messages.lock().unwrap();
                        inbox.missed += batch.missed;
                        inbox.alerts.extend(batch.alerts);
                        if let Some(at) = next {
                            wait = (at - reminders::now()).clamp(0, 30) as u64;
                        }
                    }
                    Err(e) => {
                        messages.lock().unwrap().error = Some(e);
                        conn = None;
                    }
                }
                // Periksa jam lagi setelah laptop bangun, meski tidak ada perubahan data.
                if let Err(mpsc::RecvTimeoutError::Disconnected) =
                    rx.recv_timeout(Duration::from_secs(wait))
                {
                    break;
                }
            }
        });
        Self { wake, inbox }
    }
}
