#![cfg_attr(target_os = "android", allow(dead_code))]

mod cover;
mod driver;
mod headset;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
mod metadata;
mod platform;
mod session;
#[cfg(test)]
mod tests;
mod types;
#[cfg(target_os = "windows")]
mod windows;

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use sc_app::Builder;
use sc_net::Net;
use sc_player::Player;
use tokio::sync::{broadcast, mpsc};
use tokio::task::AbortHandle;

use crate::cover::RemoteCoverCache;
use crate::driver::NoopDriver;
use crate::headset::HookSlot;
use crate::session::{SessionArgs, SessionDeps, ShellCallback};

pub use crate::cover::{LocalCovers, RemoteCoverCache as MediaCoverCache};
pub use crate::driver::MediaKeysDriver;
pub use crate::headset::{HeadsetHook, HeadsetKey, Replay};
pub use crate::metadata::{cover_url_of, duration_of, metadata_of, secs_to_duration};
pub use crate::platform::{DISPLAY_NAME, MPRIS_BUS_SUFFIX, MainThread, SEEK_STEP_SECS};
pub use crate::session::POSITION_SYNC_INTERVAL;
pub use crate::types::{MediaKeyEvent, MediaShellEvent, PlaybackState, TrackMetadata};

const SHELL_CAPACITY: usize = 16;

enum Backend {
    System,
    Disabled,
    Custom {
        driver: Box<dyn MediaKeysDriver>,
        events: Option<mpsc::UnboundedReceiver<MediaKeyEvent>>,
    },
}

pub struct MediaKeysConfig {
    backend: Backend,
    main_thread: Option<MainThread>,
    on_shell: Option<ShellCallback>,
    local_covers: Option<LocalCovers>,
    remote_covers: Option<RemoteCoverCache>,
    sync_interval: Duration,
}

impl MediaKeysConfig {
    pub fn system() -> Self {
        Self {
            backend: Backend::System,
            main_thread: None,
            on_shell: None,
            local_covers: None,
            remote_covers: None,
            sync_interval: POSITION_SYNC_INTERVAL,
        }
    }

    pub fn disabled() -> Self {
        Self {
            backend: Backend::Disabled,
            ..Self::system()
        }
    }

    pub fn custom(
        driver: Box<dyn MediaKeysDriver>,
        events: Option<mpsc::UnboundedReceiver<MediaKeyEvent>>,
    ) -> Self {
        Self {
            backend: Backend::Custom { driver, events },
            ..Self::system()
        }
    }

    pub fn on_main_thread(
        &mut self,
        dispatch: impl Fn(Box<dyn FnOnce() + Send>) + Send + Sync + 'static,
    ) {
        self.main_thread = Some(Arc::new(dispatch));
    }

    pub fn on_shell(mut self, callback: impl Fn(MediaShellEvent) + Send + Sync + 'static) -> Self {
        self.on_shell = Some(Arc::new(callback));
        self
    }

    pub fn with_local_covers(mut self, covers: LocalCovers) -> Self {
        self.local_covers = Some(covers);
        self
    }

    pub fn with_remote_covers(mut self, net: Net, cache_dir: PathBuf) -> Self {
        self.remote_covers = Some(RemoteCoverCache::new(net, cache_dir));
        self
    }

    pub fn with_remote_cover_cache(mut self, cache: RemoteCoverCache) -> Self {
        self.remote_covers = Some(cache);
        self
    }

    pub fn with_position_sync_interval(mut self, interval: Duration) -> Self {
        self.sync_interval = interval;
        self
    }
}

impl Default for MediaKeysConfig {
    fn default() -> Self {
        Self::system()
    }
}

struct Running {
    task: Option<AbortHandle>,
    _deps: Option<Arc<SessionDeps>>,
}

impl Drop for Running {
    fn drop(&mut self) {
        if let Some(task) = self.task.take() {
            task.abort();
        }
    }
}

struct Inner {
    driver: Arc<dyn MediaKeysDriver>,
    disabled: bool,
    stopped: AtomicBool,
    shell_tx: broadcast::Sender<MediaShellEvent>,
    headset: HookSlot,
    running: Mutex<Option<Running>>,
}

#[derive(Clone)]
pub struct MediaKeysHandle {
    inner: Arc<Inner>,
}

impl MediaKeysHandle {
    pub fn attach_window(&self, hwnd: isize) {
        if self.inner.disabled || self.inner.stopped.load(Ordering::Acquire) {
            return;
        }
        self.inner.driver.attach_window(hwnd);
    }

    pub fn set_headset(&self, hook: Option<Arc<dyn HeadsetHook>>) {
        *self
            .inner
            .headset
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = hook;
    }

    pub fn shell_events(&self) -> broadcast::Receiver<MediaShellEvent> {
        self.inner.shell_tx.subscribe()
    }

    pub fn shutdown(&self) {
        if self.inner.stopped.swap(true, Ordering::AcqRel) {
            return;
        }
        let running = self
            .inner
            .running
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        drop(running);
        self.inner.driver.shutdown();
    }
}

pub fn register(app: &mut Builder, config: MediaKeysConfig, player: Player) -> MediaKeysHandle {
    let disabled = matches!(config.backend, Backend::Disabled);
    let main_thread = config.main_thread;
    let on_shell = config.on_shell;
    let local_covers = config.local_covers;
    let remote_covers = config.remote_covers.map(Arc::new);
    let sync_interval = config.sync_interval;

    let (driver, events_rx): (Arc<dyn MediaKeysDriver>, Option<_>) = match config.backend {
        Backend::System => {
            let (tx, rx) = mpsc::unbounded_channel();
            let driver = platform::create_driver(main_thread, tx);
            (Arc::from(driver), Some(rx))
        }
        Backend::Disabled => (Arc::new(NoopDriver), None),
        Backend::Custom { driver, events } => (Arc::from(driver), events),
    };

    let (shell_tx, _) = broadcast::channel(SHELL_CAPACITY);
    let headset = HookSlot::default();
    let (task, deps) = if disabled {
        (None, None)
    } else {
        let player_rx = player.subscribe();
        let bus_rx = app.store().bus().subscribe();
        let deps = Arc::new(SessionDeps {
            player,
            store: app.store().clone(),
        });
        let args = SessionArgs {
            driver: Arc::clone(&driver),
            deps: Arc::downgrade(&deps),
            player_rx,
            bus_rx,
            events_rx,
            shell_tx: shell_tx.clone(),
            headset: headset.clone(),
            on_shell,
            local_covers,
            remote_covers,
            sync_interval,
        };
        let task = app.runtime().spawn(session::run(args)).abort_handle();
        (Some(task), Some(deps))
    };

    let handle = MediaKeysHandle {
        inner: Arc::new(Inner {
            driver,
            disabled,
            stopped: AtomicBool::new(false),
            shell_tx,
            headset,
            running: Mutex::new(Some(Running { task, _deps: deps })),
        }),
    };
    app.provide(handle.clone());
    handle
}
