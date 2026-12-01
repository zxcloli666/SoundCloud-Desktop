mod inbox;
#[cfg(any(target_os = "linux", test))]
mod linux;
mod lock;
#[cfg(target_os = "macos")]
mod macos;
mod rpc;
mod scheme;
#[cfg(any(target_os = "windows", test))]
mod windows;

use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

use sc_app::{Builder, Event, Slice};
use serde::{Deserialize, Serialize};
use tokio::net::TcpListener as TokioTcpListener;
use tokio::sync::broadcast;
use tokio::task::AbortHandle;
use ts_rs::TS;

use crate::inbox::{Inbox, looks_like_sc_url};

pub use crate::inbox::{InstanceLink, PENDING_TTL, parse_link};
pub use crate::lock::{Acquire, InstanceError, InstanceLock, acquire};
pub use crate::rpc::ParseLinkArgs;

pub const SLICE_KEY: &str = "instance.state";
pub const LINK_EVENT: &str = "instance.link";
pub const FOCUS_EVENT: &str = "instance.focus";
pub const SCHEME: &str = "sc";
pub const NO_CUSTOM_CSS_ARG: &str = "--no-custom-css";
pub const LOGIN_ARG: &str = "--autostart";
pub const ENTRY_NAME: &str = "soundcloud-desktop";
pub const DISPLAY_NAME: &str = "SoundCloud Desktop";

const FOCUS_CAPACITY: usize = 32;

#[derive(Debug, Clone)]
pub struct InstanceConfig {
    pub scheme: String,
    pub entry_name: String,
    pub display_name: String,
    pub scheme_dir: Option<PathBuf>,
    pub exe: Option<PathBuf>,
    pub launch_args: Vec<String>,
    pub register_on_start: bool,
    pub single_instance: bool,
}

impl InstanceConfig {
    pub fn system() -> Self {
        Self {
            scheme: SCHEME.to_owned(),
            entry_name: ENTRY_NAME.to_owned(),
            display_name: DISPLAY_NAME.to_owned(),
            scheme_dir: None,
            exe: None,
            launch_args: Vec::new(),
            register_on_start: true,
            single_instance: true,
        }
    }

    pub fn in_dir(scheme_dir: impl Into<PathBuf>) -> Self {
        Self {
            scheme_dir: Some(scheme_dir.into()),
            register_on_start: false,
            ..Self::system()
        }
    }
}

impl Default for InstanceConfig {
    fn default() -> Self {
        Self::system()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct InstanceState {
    pub safe_mode: bool,
    pub has_pending_link: bool,
}

pub fn has_no_custom_css<S: AsRef<str>>(args: &[S]) -> bool {
    args.iter().any(|arg| arg.as_ref() == NO_CUSTOM_CSS_ARG)
}

pub fn is_login_launch<S: AsRef<str>>(args: &[S]) -> bool {
    args.iter().any(|arg| arg.as_ref() == LOGIN_ARG)
}

pub fn register_scheme(config: &InstanceConfig) -> Result<(), String> {
    scheme::register(config)
}

pub(crate) struct Inner {
    inbox: Inbox,
    slice: Slice<InstanceState>,
    link_event: Event<InstanceLink>,
    focus_event: Event<()>,
    focus_tx: broadcast::Sender<()>,
    safe_mode_tx: broadcast::Sender<()>,
    state_lock: Mutex<()>,
}

impl Inner {
    fn publish(&self, safe_mode: Option<bool>) {
        let _guard = self
            .state_lock
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let current = self.slice.get();
        let next = InstanceState {
            safe_mode: safe_mode.unwrap_or(current.safe_mode),
            has_pending_link: self.inbox.has_pending(Instant::now()),
        };
        if current != next {
            self.slice.set(next);
        }
    }

    fn ingest_link(&self, raw: &str) -> bool {
        match parse_link(raw) {
            Ok(link) => {
                if !self.inbox.accept(&link, Instant::now()) {
                    return false;
                }
                self.publish(None);
                self.link_event.emit(&link);
                true
            }
            Err(error) => {
                tracing::warn!(%error, "ignored invalid sc:// link");
                false
            }
        }
    }

    fn handle_launch_args<S: AsRef<str>>(&self, args: &[S]) {
        if has_no_custom_css(args) {
            self.publish(Some(true));
        }
        for arg in args {
            let text = arg.as_ref();
            if looks_like_sc_url(text) {
                self.ingest_link(text);
            }
        }
    }

    pub(crate) fn handle_second_instance<S: AsRef<str>>(&self, args: &[S]) {
        if has_no_custom_css(args) {
            self.publish(Some(true));
            let _ = self.safe_mode_tx.send(());
        }
        let mut accepted = 0usize;
        for arg in args {
            let text = arg.as_ref();
            if looks_like_sc_url(text) && self.ingest_link(text) {
                accepted += 1;
            }
        }
        if !is_login_launch(args) || accepted > 0 {
            self.request_focus();
        }
    }

    fn open_urls<S: AsRef<str>>(&self, urls: &[S]) {
        let mut accepted = 0usize;
        for url in urls {
            if self.ingest_link(url.as_ref()) {
                accepted += 1;
            }
        }
        if accepted > 0 {
            self.request_focus();
        }
    }

    fn request_focus(&self) {
        self.focus_event.emit(&());
        let _ = self.focus_tx.send(());
    }

    fn take_pending(&self) -> Option<InstanceLink> {
        let link = self.inbox.take(Instant::now());
        self.publish(None);
        link
    }
}

struct Running {
    _lock: InstanceLock,
    task: AbortHandle,
}

impl Drop for Running {
    fn drop(&mut self) {
        self.task.abort();
    }
}

#[derive(Clone)]
pub struct InstanceHandle {
    inner: Arc<Inner>,
    running: Arc<Mutex<Option<Running>>>,
    port: Option<u16>,
}

impl InstanceHandle {
    pub fn open_urls<S: AsRef<str>>(&self, urls: &[S]) {
        self.inner.open_urls(urls);
    }

    pub fn take_pending(&self) -> Option<InstanceLink> {
        self.inner.take_pending()
    }

    pub fn has_pending_link(&self) -> bool {
        self.inner.inbox.has_pending(Instant::now())
    }

    pub fn focus_requests(&self) -> broadcast::Receiver<()> {
        self.inner.focus_tx.subscribe()
    }

    pub fn safe_mode_requests(&self) -> broadcast::Receiver<()> {
        self.inner.safe_mode_tx.subscribe()
    }

    pub fn slice(&self) -> &Slice<InstanceState> {
        &self.inner.slice
    }

    pub fn port(&self) -> Option<u16> {
        self.port
    }

    pub fn shutdown(&self) {
        let running = self
            .running
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        drop(running);
    }
}

pub fn register(
    app: &mut Builder,
    config: InstanceConfig,
    lock: Option<InstanceLock>,
) -> Result<InstanceHandle, InstanceError> {
    let lock = match lock {
        Some(lock) => Some(lock),
        None if config.single_instance => {
            match acquire(&app.config().data_dir, &config.launch_args)? {
                Acquire::Primary(lock) => Some(lock),
                Acquire::Secondary => return Err(InstanceError::AlreadyRunning),
            }
        }
        None => None,
    };

    if config.register_on_start
        && !cfg!(debug_assertions)
        && let Err(error) = scheme::register(&config)
    {
        tracing::warn!(%error, "failed to register url scheme");
    }

    let slice = app.slice(
        SLICE_KEY,
        InstanceState {
            safe_mode: false,
            has_pending_link: false,
        },
    );
    let link_event = app.event::<InstanceLink>(LINK_EVENT);
    let focus_event = app.event::<()>(FOCUS_EVENT);
    let (focus_tx, _) = broadcast::channel(FOCUS_CAPACITY);
    let (safe_mode_tx, _) = broadcast::channel(FOCUS_CAPACITY);

    let inner = Arc::new(Inner {
        inbox: Inbox::default(),
        slice,
        link_event,
        focus_event,
        focus_tx,
        safe_mode_tx,
        state_lock: Mutex::new(()),
    });

    inner.handle_launch_args(&config.launch_args);

    let (running, port) = match lock {
        Some(mut lock) => {
            let port = lock.port();
            let token = lock.token().to_owned();
            let std_listener = lock.take_listener().expect("fresh lock has a listener");
            std_listener.set_nonblocking(true)?;
            let _entered = app.runtime().enter();
            let listener = TokioTcpListener::from_std(std_listener)?;
            let task = app
                .runtime()
                .spawn(lock::serve(listener, token, Arc::clone(&inner)))
                .abort_handle();
            (Some(Running { _lock: lock, task }), Some(port))
        }
        None => (None, None),
    };

    let handle = InstanceHandle {
        inner,
        running: Arc::new(Mutex::new(running)),
        port,
    };
    app.provide(handle.clone());
    rpc::register_methods(app);
    Ok(handle)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_safe_mode_and_login_flags_exactly() {
        assert!(has_no_custom_css(&["app", NO_CUSTOM_CSS_ARG]));
        assert!(!has_no_custom_css(&["app", "--no-custom-css=1"]));
        assert!(is_login_launch(&["app", LOGIN_ARG]));
        assert!(!is_login_launch(&["app", "--autostart=1"]));
    }
}
