use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use windows::Data::Xml::Dom::XmlDocument;
use windows::Foundation::TypedEventHandler;
use windows::UI::Notifications::{
    NotificationSetting, ToastActivatedEventArgs, ToastDismissedEventArgs, ToastFailedEventArgs,
    ToastNotification, ToastNotificationManager, ToastNotifier,
};
use windows::core::{HSTRING, IInspectable, Interface, Ref};

use crate::driver::{ClickCallback, NoopDriver, NotifyDriver, NotifyStatus, PreparedAlert};
use crate::toast_xml;

const MAX_ACTIVE_TOASTS: usize = 64;

struct WindowsDriver {
    notifier: Mutex<Option<ToastNotifier>>,
    status: Arc<Mutex<NotifyStatus>>,
    active: Arc<Mutex<HashMap<String, ToastNotification>>>,
    on_click: ClickCallback,
}

impl NotifyDriver for WindowsDriver {
    fn show(&self, alert: &PreparedAlert) {
        let guard = self.notifier.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(notifier) = guard.as_ref() else {
            return;
        };
        if let Ok(setting) = notifier.Setting() {
            let next = map_setting(setting);
            let allowed = next.is_available();
            *self.status.lock().unwrap_or_else(PoisonError::into_inner) = next;
            if !allowed {
                return;
            }
        }
        let xml = toast_xml::build(alert);
        let Ok(doc) = XmlDocument::new() else {
            return;
        };
        if let Err(error) = doc.LoadXml(&HSTRING::from(xml)) {
            tracing::warn!(%error, "windows toast xml failed to load");
            return;
        }
        let toast = match ToastNotification::CreateToastNotification(&doc) {
            Ok(toast) => toast,
            Err(error) => {
                tracing::warn!(%error, "windows toast creation failed");
                return;
            }
        };
        let (tag, group) = toast_xml::tag_and_group(alert);
        let _ = toast.SetTag(&HSTRING::from(&tag));
        let _ = toast.SetGroup(&HSTRING::from(&group));

        attach_handlers(&toast, &tag, &alert.id, &self.active, &self.on_click);
        {
            let mut active = self.active.lock().unwrap_or_else(PoisonError::into_inner);
            if active.len() >= MAX_ACTIVE_TOASTS && !active.contains_key(&tag) {
                active.clear();
            }
            active.insert(tag.clone(), toast.clone());
        }
        if let Err(error) = notifier.Show(&toast) {
            self.active
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .remove(&tag);
            tracing::warn!(%error, "windows toast show failed");
        } else {
            crate::audio::play(alert.sound);
        }
    }

    fn status(&self) -> NotifyStatus {
        self.status
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn shutdown(&self) {
        self.active
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clear();
        *self.notifier.lock().unwrap_or_else(PoisonError::into_inner) = None;
    }
}

impl Drop for WindowsDriver {
    fn drop(&mut self) {
        self.shutdown();
    }
}

pub(crate) fn create(app_id: String, on_click: ClickCallback) -> Box<dyn NotifyDriver> {
    let notifier =
        match ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(&app_id)) {
            Ok(notifier) => notifier,
            Err(error) => {
                tracing::warn!(%error, app_id, "windows toast notifier unavailable");
                return Box::new(NoopDriver::unavailable(error.to_string()));
            }
        };
    let initial = notifier
        .Setting()
        .map(map_setting)
        .unwrap_or(NotifyStatus::Ready);
    Box::new(WindowsDriver {
        notifier: Mutex::new(Some(notifier)),
        status: Arc::new(Mutex::new(initial)),
        active: Arc::new(Mutex::new(HashMap::new())),
        on_click,
    })
}

fn attach_handlers(
    toast: &ToastNotification,
    tag: &str,
    alert_id: &str,
    active: &Arc<Mutex<HashMap<String, ToastNotification>>>,
    on_click: &ClickCallback,
) {
    let click_cb = Arc::clone(on_click);
    let click_active = Arc::clone(active);
    let click_tag = tag.to_owned();
    let fallback_id = alert_id.to_owned();
    let activated = TypedEventHandler::<ToastNotification, IInspectable>::new(
        move |_sender: Ref<'_, ToastNotification>, args: Ref<'_, IInspectable>| {
            click_active
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .remove(&click_tag);
            let id = args
                .as_ref()
                .and_then(|obj| obj.cast::<ToastActivatedEventArgs>().ok())
                .and_then(|ev| ev.Arguments().ok())
                .map(|raw| raw.to_string())
                .filter(|raw| !raw.is_empty())
                .unwrap_or_else(|| fallback_id.clone());
            click_cb(&id);
            Ok(())
        },
    );
    let _ = toast.Activated(&activated);

    let dismiss_active = Arc::clone(active);
    let dismiss_tag = tag.to_owned();
    let dismissed = TypedEventHandler::<ToastNotification, ToastDismissedEventArgs>::new(
        move |_sender: Ref<'_, ToastNotification>, _args: Ref<'_, ToastDismissedEventArgs>| {
            dismiss_active
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .remove(&dismiss_tag);
            Ok(())
        },
    );
    let _ = toast.Dismissed(&dismissed);

    let fail_active = Arc::clone(active);
    let fail_tag = tag.to_owned();
    let failed = TypedEventHandler::<ToastNotification, ToastFailedEventArgs>::new(
        move |_sender: Ref<'_, ToastNotification>, _args: Ref<'_, ToastFailedEventArgs>| {
            fail_active
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .remove(&fail_tag);
            Ok(())
        },
    );
    let _ = toast.Failed(&failed);
}

fn map_setting(setting: NotificationSetting) -> NotifyStatus {
    if setting == NotificationSetting::Enabled {
        NotifyStatus::Ready
    } else {
        NotifyStatus::Denied
    }
}
