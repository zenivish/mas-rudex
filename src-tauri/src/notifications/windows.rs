use super::{Alarm, Status};
use windows::{
    core::HSTRING,
    Data::Xml::Dom::XmlDocument,
    Foundation::DateTime,
    UI::Notifications::{
        NotificationSetting, ScheduledToastNotification, ToastNotification,
        ToastNotificationManager, ToastNotifier,
    },
};

fn notifier() -> windows::core::Result<ToastNotifier> {
    ToastNotificationManager::CreateToastNotifierWithId(&"id.masrudex.desktop".into())
}

fn document(text: &str) -> windows::core::Result<XmlDocument> {
    let xml = XmlDocument::new()?;
    let body = text
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    xml.LoadXml(&format!(r#"<toast><visual><binding template="ToastGeneric"><text>Mas Rudex</text><text>{body}</text></binding></visual></toast>"#).into())?;
    Ok(xml)
}

// On a new installation Windows can return ERROR_NOT_FOUND until the first
// Show call creates the per-app notification settings. Respect explicit blocks.
fn enabled(sender: &ToastNotifier, first: bool) -> bool {
    match sender.Setting() {
        Ok(value) => value == NotificationSetting::Enabled,
        Err(err) if first && err.code().0 as u32 == 0x80070490 => {
            show(sender, "Pengingat Mas Rudex diaktifkan untuk pertama kali.").is_ok()
        }
        Err(_) => false,
    }
}

fn show(sender: &ToastNotifier, text: &str) -> windows::core::Result<()> {
    sender.Show(&ToastNotification::CreateToastNotification(&document(
        text,
    )?)?)
}

pub fn test() -> bool {
    let Ok(sender) = notifier() else { return false };
    match sender.Setting() {
        Ok(NotificationSetting::Enabled) => show(&sender, "Pengingat Mas Rudex aktif.").is_ok(),
        Err(err) if err.code().0 as u32 == 0x80070490 => {
            show(&sender, "Pengingat Mas Rudex aktif.").is_ok()
        }
        _ => false,
    }
}

fn delivery(at: i64) -> DateTime {
    DateTime {
        UniversalTime: (at + 11_644_473_600) * 10_000_000,
    }
}

pub fn schedule(plan: &[Alarm]) -> Status {
    let mut status = Status::default();
    let Ok(sender) = notifier() else {
        return status;
    };
    status.enabled = enabled(&sender, !plan.is_empty());
    status.exact = true;
    let Ok(items) = sender.GetScheduledToastNotifications() else {
        return status;
    };
    // Windows accepts at most 4096 scheduled toasts per app. Leave unchanged
    // alarms in place so editing one task never rebuilds the whole queue.
    let mut wanted: std::collections::BTreeMap<_, _> = plan
        .iter()
        .take(4096)
        .map(|alarm| (format!("mr{:x}", alarm.at), alarm))
        .collect();
    let mut stale = Vec::new();
    for item in items {
        let Ok(id) = item.Id() else { continue };
        let id = id.to_string_lossy();
        if !id.starts_with("mr") {
            continue;
        }
        if let Some(alarm) = wanted.get(&id) {
            if item
                .DeliveryTime()
                .is_ok_and(|d| d.UniversalTime == delivery(alarm.at).UniversalTime)
                && item.Content().and_then(|d| d.GetXml()).is_ok_and(|xml| {
                    document(&alarm.text)
                        .and_then(|d| d.GetXml())
                        .is_ok_and(|value| value == xml)
                })
            {
                wanted.remove(&id);
                status.scheduled += 1;
                continue;
            }
        }
        stale.push(item);
    }
    for item in stale {
        if sender.RemoveFromSchedule(&item).is_err() {
            return Status::default();
        }
    }
    if status.enabled {
        for (id, alarm) in wanted {
            let Ok(doc) = document(&alarm.text) else {
                continue;
            };
            if ScheduledToastNotification::CreateScheduledToastNotification(
                &doc,
                delivery(alarm.at),
            )
            .and_then(|toast| {
                toast.SetId(&HSTRING::from(id))?;
                sender.AddToSchedule(&toast)
            })
            .is_ok()
            {
                status.scheduled += 1
            }
        }
    }
    status
}

#[cfg(test)]
mod tests {
    #[test]
    fn scheduled_toasts_use_utc_filetime() {
        assert_eq!(super::delivery(0).UniversalTime, 116_444_736_000_000_000);
        assert_eq!(
            super::delivery(60).UniversalTime - super::delivery(0).UniversalTime,
            600_000_000
        );
    }
}
