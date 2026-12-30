use std::ffi::OsString;
use std::io;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use sc_app::Slice;
use sc_net::Net;
use sc_settings::SettingsHandle;
use semver::Version;
use tokio::runtime::Handle;
use tokio::sync::watch;
use tokio::task::AbortHandle;
use tokio::time::MissedTickBehavior;

use crate::config::SkipCallback;
use crate::install::{Launch, Runner};
use crate::status::{UpdatePhase, UpdaterStatus};

const FIRST_ID: u32 = 0xD000_0000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Pending {
    pub version: String,
    pub url: String,
    pub signature: String,
}

#[derive(Default)]
pub(crate) struct State {
    pub update: Option<Pending>,
    pub dismissed: Option<String>,
    pub skipped: Option<String>,
    pub cancel: Option<watch::Sender<bool>>,
    pub launch: Option<Launch>,
    pub ticker: Option<AbortHandle>,
    pub closed: bool,
}

pub(crate) struct Inner {
    pub net: Net,
    pub settings: SettingsHandle,
    pub runtime: Handle,
    pub slice: Slice<UpdaterStatus>,
    pub manifests: Vec<String>,
    pub release: Option<String>,
    pub release_en: Option<String>,
    pub mirror: String,
    pub pubkey: String,
    pub current: Option<Version>,
    pub targets: Vec<String>,
    pub target: PathBuf,
    pub exe: PathBuf,
    pub args: Vec<String>,
    pub parts: PathBuf,
    pub runner: Arc<dyn Runner>,
    pub on_skip: Option<SkipCallback>,
    pub ids: AtomicU32,
    pub state: Mutex<State>,
    pub ready: watch::Sender<bool>,
}

#[derive(Clone)]
pub struct UpdaterHandle {
    pub(crate) inner: Arc<Inner>,
}

impl UpdaterHandle {
    pub fn status(&self) -> UpdaterStatus {
        self.inner.slice.get()
    }

    pub fn slice(&self) -> &Slice<UpdaterStatus> {
        &self.inner.slice
    }

    pub fn cancel(&self) -> UpdaterStatus {
        let state = self.state();
        let cancellable = self.inner.slice.read(|status| {
            matches!(
                status.phase,
                UpdatePhase::Downloading { .. } | UpdatePhase::Verifying
            )
        });
        if cancellable && let Some(cancel) = &state.cancel {
            cancel.send_replace(true);
        }
        self.inner.slice.get()
    }

    pub fn dismiss(&self) -> UpdaterStatus {
        let mut state = self.state();
        self.inner.slice.update(|status| {
            state.dismissed = status
                .release
                .as_ref()
                .map(|release| release.version.clone());
            status.prompt = false;
        });
        self.inner.slice.get()
    }

    pub fn skip_version(&self, version: Option<String>) -> UpdaterStatus {
        let target = {
            let mut state = self.state();
            let mut chosen = version
                .map(|v| v.trim().to_owned())
                .filter(|v| !v.is_empty());
            self.inner.slice.update(|status| {
                if chosen.is_none() {
                    chosen = status
                        .release
                        .as_ref()
                        .map(|release| release.version.clone());
                }
                state.skipped = chosen.clone();
                if chosen.is_some() {
                    state.dismissed = chosen.clone();
                }
                status.skipped_version = chosen.clone();
                status.prompt = false;
            });
            chosen
        };
        if let Some(callback) = &self.inner.on_skip {
            callback(target);
        }
        self.inner.slice.get()
    }

    pub fn open(&self) -> UpdaterStatus {
        let _state = self.state();
        self.inner.slice.update(|status| {
            if status.release.is_some() {
                status.prompt = true;
            }
        });
        self.inner.slice.get()
    }

    pub fn ready(&self) -> watch::Receiver<bool> {
        self.inner.ready.subscribe()
    }

    pub fn relaunch(&self) -> io::Result<()> {
        self.relaunch_with_env(&[])
    }

    pub fn relaunch_with_env(&self, env: &[(&str, Option<OsString>)]) -> io::Result<()> {
        let Some(mut launch) = self.state().launch.clone() else {
            return Ok(());
        };
        launch.env = env
            .iter()
            .map(|(key, value)| ((*key).to_owned(), value.clone()))
            .collect();
        self.inner.runner.relaunch(&launch)
    }

    pub fn shutdown(&self) {
        let mut state = self.state();
        state.closed = true;
        if let Some(ticker) = state.ticker.take() {
            ticker.abort();
        }
        if let Some(cancel) = &state.cancel {
            cancel.send_replace(true);
        }
    }

    pub(crate) fn start(&self, every: Duration) {
        let handle = self.clone();
        let ticker = self.inner.runtime.spawn(async move {
            let mut ticks = tokio::time::interval(every);
            ticks.set_missed_tick_behavior(MissedTickBehavior::Delay);
            loop {
                ticks.tick().await;
                handle.check_now(false).await;
            }
        });
        self.state().ticker = Some(ticker.abort_handle());
    }

    pub(crate) fn state(&self) -> MutexGuard<'_, State> {
        self.inner
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn next_id(&self) -> u32 {
        FIRST_ID | self.inner.ids.fetch_add(1, Ordering::Relaxed)
    }

    pub(crate) fn set_phase(&self, phase: UpdatePhase) {
        self.inner.slice.update(|status| status.phase = phase);
    }
}
