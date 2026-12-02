mod activity;
mod driver;
mod follow;
mod input;
mod pacing;
mod show;
mod status;
mod system;
mod text;
mod worker;

#[cfg(test)]
mod tests;

use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use sc_app::Builder;
use sc_player::Player;
use sc_settings::SettingsHandle;
use scd_settings::DesktopSettingsHandle;
use tokio::sync::watch;

use crate::follow::{Follower, Sources};
use crate::system::SystemDriver;
use crate::worker::Worker;

pub use crate::activity::{Activity, Button, Party, StatusLine};
pub use crate::driver::{DriverError, PresenceDriver};
pub use crate::status::{DiscordStatus, SLICE_KEY};

pub const CLIENT_ID: &str = "1431978756687265872";

const STOP_WAIT: Duration = Duration::from_secs(2);

enum Backend {
    System,
    Disabled,
    Custom(Box<dyn PresenceDriver>),
}

pub struct DiscordConfig {
    backend: Backend,
}

impl DiscordConfig {
    pub fn system() -> Self {
        Self {
            backend: Backend::System,
        }
    }

    pub fn disabled() -> Self {
        Self {
            backend: Backend::Disabled,
        }
    }

    pub fn custom(driver: Box<dyn PresenceDriver>) -> Self {
        Self {
            backend: Backend::Custom(driver),
        }
    }
}

impl Default for DiscordConfig {
    fn default() -> Self {
        Self::system()
    }
}

struct Inner {
    lyric: watch::Sender<Option<String>>,
    party: watch::Sender<Option<Party>>,
    status: watch::Receiver<DiscordStatus>,
    stop: watch::Sender<bool>,
    done: Mutex<Option<Receiver<()>>>,
}

#[derive(Clone)]
pub struct DiscordHandle {
    inner: Arc<Inner>,
}

impl DiscordHandle {
    pub fn set_lyric(&self, line: Option<String>) {
        self.inner.lyric.send_if_modified(|current| {
            let changed = *current != line;
            if changed {
                *current = line;
            }
            changed
        });
    }

    pub fn set_party(&self, party: Option<Party>) {
        self.inner.party.send_if_modified(|current| {
            let changed = *current != party;
            if changed {
                *current = party;
            }
            changed
        });
    }

    pub fn status(&self) -> DiscordStatus {
        *self.inner.status.borrow()
    }

    pub fn shutdown(&self) {
        self.inner.stop.send_replace(true);
        let done = self
            .inner
            .done
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        if let Some(done) = done {
            let _ = done.recv_timeout(STOP_WAIT);
        }
    }
}

pub fn register(
    app: &mut Builder,
    config: DiscordConfig,
    player: Player,
    settings: SettingsHandle,
    desktop: DesktopSettingsHandle,
) -> DiscordHandle {
    let slice = app.slice(SLICE_KEY, DiscordStatus::Idle);
    let (lyric_tx, lyric_rx) = watch::channel(None);
    let (party_tx, party_rx) = watch::channel(None);
    let (status_tx, status_rx) = watch::channel(DiscordStatus::Idle);
    let (stop_tx, stop_rx) = watch::channel(false);
    let mut follower = Follower::new(Sources {
        player,
        settings,
        desktop,
    });
    let (input_tx, input_rx) = watch::channel(follower.input(None, None));
    let driver: Option<Box<dyn PresenceDriver>> = match config.backend {
        Backend::System => Some(Box::new(SystemDriver::new(CLIENT_ID.to_owned()))),
        Backend::Disabled => None,
        Backend::Custom(driver) => Some(driver),
    };
    let done = driver.map(|driver| {
        let worker = Worker::new(driver, input_rx, stop_rx, status_tx);
        follow::spawn(
            app,
            follower,
            input_tx,
            lyric_rx,
            party_rx,
            status_rx.clone(),
            slice,
        );
        run_thread(worker)
    });
    DiscordHandle {
        inner: Arc::new(Inner {
            lyric: lyric_tx,
            party: party_tx,
            status: status_rx,
            stop: stop_tx,
            done: Mutex::new(done),
        }),
    }
}

fn run_thread(worker: Worker) -> Receiver<()> {
    let (done_tx, done_rx) = mpsc::channel();
    let spawned = thread::Builder::new()
        .name("scd-discord".to_owned())
        .spawn(move || {
            match tokio::runtime::Builder::new_current_thread()
                .enable_time()
                .build()
            {
                Ok(runtime) => runtime.block_on(worker.run()),
                Err(error) => tracing::error!(%error, "discord worker runtime did not start"),
            }
            let _ = done_tx.send(());
        });
    if let Err(error) = spawned {
        tracing::error!(%error, "discord worker thread did not start");
    }
    done_rx
}
