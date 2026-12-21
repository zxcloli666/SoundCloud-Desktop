use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};

use futures_util::StreamExt;
use tokio::runtime::Handle;
use tokio::sync::mpsc;
use tokio::task::AbortHandle;
use zbus::zvariant::Value;
use zbus::{Connection, Proxy};

use crate::driver::{ClickCallback, NotifyDriver, NotifyStatus, PreparedAlert};
use crate::markup;
use crate::sound::linux_sound;

const DESTINATION: &str = "org.freedesktop.Notifications";
const OBJECT_PATH: &str = "/org/freedesktop/Notifications";
const INTERFACE: &str = "org.freedesktop.Notifications";
const DEFAULT_ACTION: &str = "default";
const DEFAULT_ACTION_LABEL: &str = "Open";
const CATEGORY: &str = "im.received";

struct LinuxDriver {
    tx: Mutex<Option<mpsc::UnboundedSender<PreparedAlert>>>,
    status: Arc<Mutex<NotifyStatus>>,
    task: Mutex<Option<AbortHandle>>,
}

impl NotifyDriver for LinuxDriver {
    fn show(&self, alert: &PreparedAlert) {
        let guard = self.tx.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(tx) = guard.as_ref() {
            let _ = tx.send(alert.clone());
        }
    }

    fn status(&self) -> NotifyStatus {
        self.status
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn shutdown(&self) {
        *self.tx.lock().unwrap_or_else(PoisonError::into_inner) = None;
        if let Some(task) = self
            .task
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
        {
            task.abort();
        }
    }
}

impl Drop for LinuxDriver {
    fn drop(&mut self) {
        self.shutdown();
    }
}

pub(crate) fn create(
    app_name: String,
    package: String,
    runtime: Handle,
    on_click: ClickCallback,
) -> Box<dyn NotifyDriver> {
    let (tx, rx) = mpsc::unbounded_channel();
    let status = Arc::new(Mutex::new(NotifyStatus::Ready));
    let entry = desktop_entry_name(
        std::env::var("FLATPAK_ID").ok().as_deref(),
        std::env::var("GIO_LAUNCHED_DESKTOP_FILE").ok().as_deref(),
        &package,
    );
    let task_status = Arc::clone(&status);
    let task = runtime
        .spawn(run_loop(app_name, entry, rx, task_status, on_click))
        .abort_handle();
    Box::new(LinuxDriver {
        tx: Mutex::new(Some(tx)),
        status,
        task: Mutex::new(Some(task)),
    })
}

async fn run_loop(
    app_name: String,
    desktop_entry: String,
    mut rx: mpsc::UnboundedReceiver<PreparedAlert>,
    status: Arc<Mutex<NotifyStatus>>,
    on_click: ClickCallback,
) {
    let connection = match Connection::session().await {
        Ok(connection) => connection,
        Err(error) => {
            tracing::warn!(%error, "linux session dbus unavailable for notifications");
            *status.lock().unwrap_or_else(PoisonError::into_inner) =
                NotifyStatus::Unavailable(error.to_string());
            return;
        }
    };
    let proxy = match Proxy::new(&connection, DESTINATION, OBJECT_PATH, INTERFACE).await {
        Ok(proxy) => proxy,
        Err(error) => {
            tracing::warn!(%error, "linux notification proxy failed");
            *status.lock().unwrap_or_else(PoisonError::into_inner) =
                NotifyStatus::Unavailable(error.to_string());
            return;
        }
    };
    let mut invoked = match proxy.receive_signal("ActionInvoked").await {
        Ok(stream) => stream,
        Err(error) => {
            tracing::warn!(%error, "linux notification ActionInvoked subscription failed");
            *status.lock().unwrap_or_else(PoisonError::into_inner) =
                NotifyStatus::Unavailable(error.to_string());
            return;
        }
    };
    let mut closed = match proxy.receive_signal("NotificationClosed").await {
        Ok(stream) => stream,
        Err(error) => {
            tracing::warn!(%error, "linux notification NotificationClosed subscription failed");
            *status.lock().unwrap_or_else(PoisonError::into_inner) =
                NotifyStatus::Unavailable(error.to_string());
            return;
        }
    };

    let mut group_to_id: HashMap<String, u32> = HashMap::new();
    let mut id_to_alert: HashMap<u32, (String, Option<String>)> = HashMap::new();

    loop {
        tokio::select! {
            maybe_alert = rx.recv() => {
                let Some(alert) = maybe_alert else {
                    break;
                };
                let replaces_id = alert
                    .group
                    .as_deref()
                    .and_then(|group| group_to_id.get(group).copied())
                    .unwrap_or(0);
                match send_notify(&connection, &app_name, &desktop_entry, replaces_id, &alert).await {
                    Ok(id) => {
                        *status.lock().unwrap_or_else(PoisonError::into_inner) = NotifyStatus::Ready;
                        crate::audio::play(alert.sound);
                        if let Some(group) = &alert.group {
                            group_to_id.insert(group.clone(), id);
                        }
                        id_to_alert.insert(id, (alert.id, alert.group));
                    }
                    Err(error) => {
                        tracing::warn!(%error, "linux dbus Notify call failed");
                        *status.lock().unwrap_or_else(PoisonError::into_inner) =
                            NotifyStatus::Unavailable(error.to_string());
                    }
                }
            }
            maybe_signal = invoked.next() => {
                let Some(signal) = maybe_signal else {
                    break;
                };
                if let Ok((id, action)) = signal.body().deserialize::<(u32, String)>()
                    && action == DEFAULT_ACTION
                    && let Some((alert_id, _)) = id_to_alert.get(&id)
                {
                    on_click(alert_id);
                }
            }
            maybe_closed = closed.next() => {
                let Some(signal) = maybe_closed else {
                    break;
                };
                if let Ok((id, _reason)) = signal.body().deserialize::<(u32, u32)>()
                    && let Some((_, Some(group))) = id_to_alert.remove(&id)
                    && group_to_id.get(&group).copied() == Some(id)
                {
                    group_to_id.remove(&group);
                }
            }
        }
    }
}

async fn send_notify(
    connection: &Connection,
    app_name: &str,
    desktop_entry: &str,
    replaces_id: u32,
    alert: &PreparedAlert,
) -> zbus::Result<u32> {
    let body = markup::escape(&alert.body);
    let actions = [DEFAULT_ACTION, DEFAULT_ACTION_LABEL];
    let sound = linux_sound(alert.sound);
    let mut hints = HashMap::from([
        ("desktop-entry", Value::from(desktop_entry)),
        ("category", Value::from(CATEGORY)),
    ]);
    if sound.suppress {
        hints.insert("suppress-sound", Value::from(true));
    } else if let Some(name) = sound.name {
        hints.insert("sound-name", Value::from(name));
    }
    let reply = connection
        .call_method(
            Some(DESTINATION),
            OBJECT_PATH,
            Some(INTERFACE),
            "Notify",
            &(
                app_name,
                replaces_id,
                desktop_entry,
                alert.title.as_str(),
                body.as_str(),
                actions.as_slice(),
                hints,
                -1i32,
            ),
        )
        .await?;
    reply.body().deserialize()
}

fn desktop_entry_name(
    flatpak_id: Option<&str>,
    launched_from: Option<&str>,
    package: &str,
) -> String {
    if let Some(id) = flatpak_id.map(str::trim).filter(|id| !id.is_empty()) {
        return id.to_owned();
    }
    launched_from
        .and_then(|path| Path::new(path).file_name())
        .and_then(|name| name.to_str())
        .and_then(|name| name.strip_suffix(".desktop"))
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| package.to_owned())
}
