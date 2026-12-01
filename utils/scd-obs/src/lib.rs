mod cover;
mod events;
mod file;
mod follow;
mod input;
mod runner;
mod server;
mod snapshot;
mod status;
mod text;
mod view;

#[cfg(test)]
mod tests;

use std::sync::Arc;

use sc_app::Builder;
use sc_net::Net;
use sc_player::Player;
use sc_settings::SettingsHandle;
use scd_settings::DesktopSettingsHandle;
use tokio::sync::watch;

use crate::cover::NetCovers;
use crate::follow::{Follower, Sources};
use crate::runner::Runner;

pub use crate::cover::{Cover, Covers};
pub use crate::status::{ObsError, ObsStatus, SLICE_KEY};

enum Backend {
    System,
    Disabled,
    Custom(Arc<dyn Covers>),
}

pub struct ObsConfig {
    backend: Backend,
}

impl ObsConfig {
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

    pub fn custom(covers: Arc<dyn Covers>) -> Self {
        Self {
            backend: Backend::Custom(covers),
        }
    }
}

impl Default for ObsConfig {
    fn default() -> Self {
        Self::system()
    }
}

struct Inner {
    status: watch::Receiver<ObsStatus>,
    stop: watch::Sender<bool>,
}

#[derive(Clone)]
pub struct ObsHandle {
    inner: Arc<Inner>,
}

impl ObsHandle {
    pub fn status(&self) -> ObsStatus {
        self.inner.status.borrow().clone()
    }

    pub fn shutdown(&self) {
        self.inner.stop.send_replace(true);
    }
}

pub fn register(
    app: &mut Builder,
    config: ObsConfig,
    net: Net,
    player: Player,
    settings: SettingsHandle,
    desktop: DesktopSettingsHandle,
) -> ObsHandle {
    let slice = app.slice(SLICE_KEY, ObsStatus::default());
    let (status_tx, status_rx) = watch::channel(ObsStatus::default());
    let (stop_tx, stop_rx) = watch::channel(false);
    let covers: Option<Arc<dyn Covers>> = match config.backend {
        Backend::System => Some(Arc::new(NetCovers(net))),
        Backend::Disabled => None,
        Backend::Custom(covers) => Some(covers),
    };
    if let Some(covers) = covers {
        let mut follower = Follower::new(Sources {
            player,
            settings,
            desktop,
            store: app.store().clone(),
        });
        let (input_tx, input_rx) = watch::channel(follower.input());
        follow::spawn(app, follower, input_tx, status_rx.clone(), slice);
        let runner = Runner {
            input: input_rx,
            stop: stop_rx,
            status: status_tx,
            covers,
        };
        app.runtime().spawn(runner.run());
    }
    ObsHandle {
        inner: Arc::new(Inner {
            status: status_rx,
            stop: stop_tx,
        }),
    }
}
