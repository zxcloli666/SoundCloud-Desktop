#![cfg_attr(target_os = "android", allow(dead_code))]

#[cfg(any(target_os = "linux", all(test, unix)))]
mod linux;
#[cfg(any(target_os = "macos", test))]
mod macos;
mod paths;
mod platform;
mod policy;
mod rpc;
mod scheme;
#[cfg(any(target_os = "windows", test))]
mod windows;

use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use sc_app::{Builder, Opener, PortError, Slice};
use sc_rpc::RpcError;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use url::Url;

pub use crate::policy::{NavigationDecision, NavigationPolicy, decide_navigation};
pub use crate::rpc::{OpenerAnswerArgs, OpenerOfferArgs, OpenerPathArgs, OpenerSettingsArgs};

pub const SLICE_KEY: &str = "opener.offer";

pub type Runner = Arc<dyn Fn(OpenAction) -> Result<(), OpenerError> + Send + Sync>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum SettingsPage {
    Microphone,
    AudioCapture,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpenAction {
    OpenUrl(String),
    Reveal(PathBuf),
    OpenDir(PathBuf),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpenerError {
    BadUrl(String),
    OutsideRoots(String),
    NotFound(String),
    NotDir(String),
    Unsupported(String),
    Launch(String),
}

impl fmt::Display for OpenerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadUrl(msg)
            | Self::OutsideRoots(msg)
            | Self::NotFound(msg)
            | Self::NotDir(msg)
            | Self::Unsupported(msg)
            | Self::Launch(msg) => f.write_str(msg),
        }
    }
}

impl std::error::Error for OpenerError {}

impl From<OpenerError> for PortError {
    fn from(error: OpenerError) -> Self {
        PortError::new(error.to_string())
    }
}

impl From<OpenerError> for RpcError {
    fn from(error: OpenerError) -> Self {
        match error {
            OpenerError::BadUrl(msg) => RpcError::new("bad_url", msg),
            OpenerError::OutsideRoots(msg) => RpcError::new("outside_roots", msg),
            OpenerError::NotFound(msg) => RpcError::new("not_found", msg),
            OpenerError::NotDir(msg) => RpcError::new("not_dir", msg),
            OpenerError::Unsupported(msg) => RpcError::new("unsupported", msg),
            OpenerError::Launch(msg) => RpcError::internal(msg),
        }
    }
}

#[derive(Clone, Default)]
pub struct OpenerConfig {
    pub roots: Vec<PathBuf>,
    pub runner: Option<Runner>,
}

impl OpenerConfig {
    pub fn new(roots: Vec<PathBuf>) -> Self {
        Self {
            roots,
            runner: None,
        }
    }

    pub fn with_runner(mut self, runner: Runner) -> Self {
        self.runner = Some(runner);
        self
    }
}

impl fmt::Debug for OpenerConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OpenerConfig")
            .field("roots", &self.roots)
            .field("custom_runner", &self.runner.is_some())
            .finish()
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct OpenerOffer {
    pub url: Option<String>,
}

pub struct SystemOpener {
    config: OpenerConfig,
}

impl SystemOpener {
    pub fn new(config: OpenerConfig) -> Self {
        Self { config }
    }

    pub fn open_url(&self, raw: &str) -> Result<(), OpenerError> {
        let parsed = scheme::validate_url(raw)?;
        self.execute(OpenAction::OpenUrl(parsed.to_string()))
    }

    pub fn open_settings(&self, page: SettingsPage) -> Result<(), OpenerError> {
        let url = platform::settings_url(page)?;
        match self.execute(OpenAction::OpenUrl(url.to_owned())) {
            Ok(()) => Ok(()),
            Err(err) => match platform::settings_fallback_url(page) {
                Some(fallback) => self.execute(OpenAction::OpenUrl(fallback.to_owned())),
                None => Err(err),
            },
        }
    }

    pub fn reveal(&self, path: &Path) -> Result<(), OpenerError> {
        let resolved = paths::resolve_in_roots(path, &self.config.roots)?;
        self.execute(OpenAction::Reveal(resolved))
    }

    pub fn open_dir(&self, path: &Path) -> Result<(), OpenerError> {
        let resolved = paths::resolve_dir_in_roots(path, &self.config.roots)?;
        self.execute(OpenAction::OpenDir(resolved))
    }

    pub fn reveal_trusted(&self, path: &Path) -> Result<(), OpenerError> {
        let resolved = paths::resolve_existing(path)?;
        self.execute(OpenAction::Reveal(resolved))
    }

    fn execute(&self, action: OpenAction) -> Result<(), OpenerError> {
        match &self.config.runner {
            Some(runner) => runner(action),
            None => platform::run(action),
        }
    }
}

impl Opener for SystemOpener {
    fn open_url(&self, url: &str) -> Result<(), PortError> {
        SystemOpener::open_url(self, url).map_err(Into::into)
    }

    fn reveal_path(&self, path: &Path) -> Result<(), PortError> {
        self.reveal_trusted(path).map_err(Into::into)
    }
}

#[derive(Clone)]
pub struct OpenerHandle {
    system: Arc<SystemOpener>,
    offer: Slice<OpenerOffer>,
    pending: Arc<Mutex<Option<String>>>,
}

impl OpenerHandle {
    pub fn open_url(&self, raw: &str) -> Result<(), OpenerError> {
        self.system.open_url(raw)
    }

    pub fn open_settings(&self, page: SettingsPage) -> Result<(), OpenerError> {
        self.system.open_settings(page)
    }

    pub fn reveal(&self, path: &Path) -> Result<(), OpenerError> {
        self.system.reveal(path)
    }

    pub fn reveal_trusted(&self, path: &Path) -> Result<(), OpenerError> {
        self.system.reveal_trusted(path)
    }

    pub fn open_dir(&self, path: &Path) -> Result<(), OpenerError> {
        self.system.open_dir(path)
    }

    pub fn offer_url(&self, raw: &str) -> bool {
        let Ok(parsed) = scheme::validate_url(raw) else {
            return false;
        };
        let mut guard = self.pending.lock().unwrap_or_else(PoisonError::into_inner);
        if guard.is_some() {
            return false;
        }
        let url = parsed.to_string();
        *guard = Some(url.clone());
        self.offer.set(OpenerOffer { url: Some(url) });
        true
    }

    pub fn answer(&self, open: bool) -> Result<(), OpenerError> {
        let pending = {
            let mut guard = self.pending.lock().unwrap_or_else(PoisonError::into_inner);
            let pending = guard.take();
            if pending.is_some() {
                self.offer.set(OpenerOffer { url: None });
            }
            pending
        };
        if open && let Some(url) = pending {
            self.open_url(&url)?;
        }
        Ok(())
    }

    pub fn handle_navigation(&self, policy: &NavigationPolicy, raw: &str) -> bool {
        let Ok(url) = Url::parse(raw) else {
            tracing::warn!("blocked invalid navigation url");
            return false;
        };
        match policy.decide(&url) {
            NavigationDecision::Allow => true,
            NavigationDecision::OfferBrowser => {
                tracing::warn!(
                    scheme = url.scheme(),
                    host = url.host_str().unwrap_or_default(),
                    "blocked external navigation"
                );
                self.offer_url(url.as_str());
                false
            }
            NavigationDecision::Block => {
                tracing::warn!(
                    scheme = url.scheme(),
                    host = url.host_str().unwrap_or_default(),
                    "blocked navigation"
                );
                false
            }
        }
    }

    pub fn handle_new_window(&self, policy: &NavigationPolicy, raw: &str) {
        let Ok(url) = Url::parse(raw) else {
            tracing::warn!("blocked invalid new-window url");
            return;
        };
        match policy.decide(&url) {
            NavigationDecision::OfferBrowser => {
                tracing::warn!(
                    scheme = url.scheme(),
                    host = url.host_str().unwrap_or_default(),
                    "intercepted external new-window request"
                );
                self.offer_url(url.as_str());
            }
            NavigationDecision::Allow | NavigationDecision::Block => {
                tracing::warn!(
                    scheme = url.scheme(),
                    host = url.host_str().unwrap_or_default(),
                    "blocked new-window request"
                );
            }
        }
    }

    pub fn slice(&self) -> &Slice<OpenerOffer> {
        &self.offer
    }
}

pub fn register(app: &mut Builder, system: Arc<SystemOpener>) -> OpenerHandle {
    let offer = app.slice(SLICE_KEY, OpenerOffer { url: None });
    let handle = OpenerHandle {
        system,
        offer,
        pending: Arc::new(Mutex::new(None)),
    };
    app.provide(handle.clone());
    rpc::register_methods(app);
    handle
}
