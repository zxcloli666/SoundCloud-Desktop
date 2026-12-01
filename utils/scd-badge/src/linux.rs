use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

use sc_notify::BadgeState;
use tokio::runtime::Handle;
use tokio::sync::watch;
use tokio::task::AbortHandle;
use zbus::zvariant::Value;

use crate::driver::BadgeDriver;
use crate::unity;

struct LinuxDriver {
    counts: watch::Sender<BadgeState>,
    task: Mutex<Option<AbortHandle>>,
}

impl BadgeDriver for LinuxDriver {
    fn apply(&self, state: BadgeState) {
        self.counts.send_replace(state);
    }

    fn shutdown(&self) {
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

pub(crate) fn create(package: String, runtime: Handle) -> Box<dyn BadgeDriver> {
    let uri = unity::app_uri(
        std::env::var("FLATPAK_ID").ok().as_deref(),
        std::env::var("GIO_LAUNCHED_DESKTOP_FILE").ok().as_deref(),
        &package,
    );
    let (counts, changes) = watch::channel(BadgeState::EMPTY);
    let task = runtime.spawn(publish(uri, changes)).abort_handle();
    Box::new(LinuxDriver {
        counts,
        task: Mutex::new(Some(task)),
    })
}

async fn publish(uri: String, mut changes: watch::Receiver<BadgeState>) {
    let connection = match zbus::Connection::session().await {
        Ok(connection) => connection,
        Err(error) => {
            tracing::debug!(%error, "linux session dbus unavailable for launcher badge");
            return;
        }
    };
    while changes.changed().await.is_ok() {
        let state = *changes.borrow_and_update();
        if let Err(error) = emit(&connection, &uri, state).await {
            tracing::debug!(%error, "linux launcher badge update signal failed");
        }
    }
}

async fn emit(connection: &zbus::Connection, uri: &str, state: BadgeState) -> zbus::Result<()> {
    let body = unity::update_body(uri, state);
    let properties = HashMap::from([
        ("count", Value::from(body.count)),
        ("count-visible", Value::from(body.count_visible)),
    ]);
    connection
        .emit_signal(
            None::<&str>,
            unity::PATH,
            unity::INTERFACE,
            unity::SIGNAL,
            &(body.app_uri.as_str(), properties),
        )
        .await
}
