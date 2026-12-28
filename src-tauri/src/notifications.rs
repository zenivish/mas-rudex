use crate::{
    reminders::{self, Alarm},
    security::Store,
};
use serde::{Deserialize, Serialize};
use std::{
    sync::{mpsc, Arc},
    time::Duration,
};
use tauri::ipc::Channel;

#[cfg(target_os = "android")]
pub mod android;
#[cfg(windows)]
pub mod windows;

#[derive(Default, Clone, Serialize, Deserialize)]
pub struct Status {
    pub enabled: bool,
    pub exact: bool,
    pub scheduled: usize,
    pub total: usize,
}

#[derive(Default, Clone, Serialize)]
pub struct Inbox {
    missed: usize,
    alerts: Vec<String>,
    error: Option<String>,
}
enum Request {
    Watch(Channel<Inbox>),
    Refresh(mpsc::Sender<Status>, bool),
}
pub struct Worker(mpsc::Sender<Request>);

impl Worker {
    pub fn watch(&self, channel: Channel<Inbox>) {
        let _ = self.0.send(Request::Watch(channel));
    }
    // Called on a blocking thread after commit. Closing immediately after Save
    // must not drop a pending native scheduling request.
    pub fn refresh(&self, check: bool) -> Status {
        let (tx, rx) = mpsc::channel();
        if self.0.send(Request::Refresh(tx, check)).is_err() {
            return Status::default();
        }
        rx.recv_timeout(Duration::from_secs(12)).unwrap_or_default()
    }
    pub fn start(store: Arc<Store>, #[cfg(target_os = "android")] native: android::Native) -> Self {
        let (send, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let mut starting = true;
            let mut inbox = Inbox::default();
            let mut listener: Option<Channel<Inbox>> = None;
            let mut reply: Option<mpsc::Sender<Status>> = None;
            let mut previous: Option<Vec<Alarm>> = None;
            let mut status = Status::default();
            let mut force = true;
            loop {
                let current = reminders::now();
                let tick = if !store.allowed() {
                    Ok(None)
                } else {
                    store.run(|db| {
                        let (batch, next) = reminders::tick(db, current, starting)?;
                        inbox.missed += batch.missed;
                        inbox.alerts.extend(batch.alerts);
                        if starting
                            || reply.is_some()
                            || (status.enabled && status.scheduled < status.total)
                        {
                            let plan = reminders::schedule(db, current)?;
                            if let Some(old) = &mut previous {
                                old.retain(|a| a.at > current);
                            }
                            if force
                                || previous.as_ref() != Some(&plan)
                                || status.scheduled < status.total
                            {
                                #[cfg(windows)]
                                let result = windows::schedule(&plan);
                                #[cfg(target_os = "android")]
                                let result = android::schedule(&native, &plan);
                                #[cfg(not(any(windows, target_os = "android")))]
                                let result = Status::default();
                                status = Status {
                                    total: plan.len(),
                                    ..result
                                };
                                if status.scheduled < status.total && (previous.as_ref() != Some(&plan))
                                {
                                    inbox.error=Some("Sebagian pengingat belum terjadwal di perangkat. Buka ikon lonceng untuk memeriksa izin.".into());
                                }
                                previous = Some(plan);
                            }
                        }
                        starting = false;
                        Ok::<_, String>(next)
                    }).map(|(next,_)|next)
                };
                let wait = match tick {
                    Ok(next) => next
                        .map(|at| (at - reminders::now()).clamp(0, 900) as u64)
                        .unwrap_or(86400),
                    Err(err) => {
                        inbox.error = Some(err);
                        60
                    }
                };
                if let Some(tx) = reply.take() {
                    let _ = tx.send(status.clone());
                }
                if let Some(channel) = listener.as_ref().filter(|_| store.allowed()) {
                    if (inbox.missed != 0 || !inbox.alerts.is_empty() || inbox.error.is_some())
                        && channel.send(inbox.clone()).is_ok()
                    {
                        inbox = Inbox::default();
                    }
                }
                force = false;
                match rx.recv_timeout(Duration::from_secs(wait)) {
                    Ok(Request::Watch(channel)) => {
                        listener = Some(channel);
                    }
                    Ok(Request::Refresh(sender, check)) => {
                        reply = Some(sender);
                        force = check
                    }
                    Err(mpsc::RecvTimeoutError::Timeout) => {}
                    Err(mpsc::RecvTimeoutError::Disconnected) => break,
                }
            }
        });
        Self(send)
    }
}
