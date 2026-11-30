mod filename;
#[cfg(any(target_os = "linux", test))]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
mod parent;
mod platform;
mod purpose;
mod rpc;
#[cfg(any(target_os = "windows", test))]
mod windows;

use std::fmt;
use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::Arc;

use sc_app::Builder;
use tokio::sync::Mutex;

use crate::filename::enforce_extension;
use crate::purpose::{build_pick_spec, build_save_spec};

pub use crate::filename::{default_save_name, normalize_cover_extension, sanitize_stem};
pub use crate::parent::{RawParent, WindowRunner};
pub use crate::purpose::{
    APP_ICON_EXTENSIONS, CHAT_BACKDROP_EXTENSIONS, CHAT_IMAGE_EXTENSIONS, COVER_IMAGE_EXTENSIONS,
    DialogFilter, DialogMode, DialogSpec, EQ_OPEN_EXTENSIONS, EqSaveFormat, LOCAL_AUDIO_EXTENSIONS,
    PickPurpose, SavePurpose, TEXT_EXTENSIONS, TRACK_AUDIO_EXTENSIONS, UPLOAD_ARTWORK_EXTENSIONS,
    UPLOAD_AUDIO_EXTENSIONS,
};
pub use crate::rpc::{DialogPickArgs, DialogSaveArgs};

pub const BUSY: &str = "busy";
pub const UNAVAILABLE: &str = "unavailable";

pub type DialogFuture = Pin<Box<dyn Future<Output = Result<Vec<PathBuf>, DialogError>> + Send>>;
pub type DialogRunner = Arc<dyn Fn(DialogSpec) -> DialogFuture + Send + Sync>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DialogError {
    Busy,
    Unavailable(String),
    BadArgs(String),
}

impl fmt::Display for DialogError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Busy => f.write_str("another dialog is already open"),
            Self::Unavailable(message) => f.write_str(message),
            Self::BadArgs(message) => f.write_str(message),
        }
    }
}

impl std::error::Error for DialogError {}

#[derive(Clone, Default)]
pub struct DialogsConfig {
    pub storage_dir: Option<PathBuf>,
    pub window: Option<WindowRunner>,
    pub runner: Option<DialogRunner>,
}

impl DialogsConfig {
    pub fn with_runner(runner: DialogRunner) -> Self {
        Self {
            runner: Some(runner),
            ..Self::default()
        }
    }
}

#[derive(Clone)]
pub struct DialogsHandle {
    storage_dir: Option<PathBuf>,
    window: Option<WindowRunner>,
    runner: Option<DialogRunner>,
    open_lock: Arc<Mutex<()>>,
}

impl DialogsHandle {
    pub async fn pick(
        &self,
        purpose: PickPurpose,
        title: Option<&str>,
        label: Option<&str>,
    ) -> Result<Vec<String>, DialogError> {
        let spec = build_pick_spec(purpose, title, label, self.storage_dir.as_deref());
        let multiple = spec.mode.is_multiple();
        let mut paths = self.run(spec).await?;
        if !multiple {
            paths.truncate(1);
        }
        Ok(paths
            .into_iter()
            .map(|path| path.to_string_lossy().into_owned())
            .collect())
    }

    pub async fn save(
        &self,
        purpose: &SavePurpose,
        name: Option<&str>,
        title: Option<&str>,
        label: Option<&str>,
    ) -> Result<Option<String>, DialogError> {
        let spec = build_save_spec(purpose, name, title, label)?;
        let enforced = spec.enforce_extension.clone();
        let mut paths = self.run(spec).await?;
        let Some(path) = paths.drain(..).next() else {
            return Ok(None);
        };
        let path = match enforced {
            Some(ext) => enforce_extension(path, &ext),
            None => path,
        };
        Ok(Some(path.to_string_lossy().into_owned()))
    }

    async fn run(&self, spec: DialogSpec) -> Result<Vec<PathBuf>, DialogError> {
        let Ok(_guard) = self.open_lock.try_lock() else {
            tracing::debug!(mode = ?spec.mode, "rejected concurrent dialog request");
            return Err(DialogError::Busy);
        };
        let mode = spec.mode;
        tracing::debug!(?mode, "opening dialog");
        let outcome = match &self.runner {
            Some(runner) => runner(spec).await,
            None => platform::run_native(spec, self.window.clone()).await,
        };
        match &outcome {
            Ok(paths) => tracing::debug!(?mode, count = paths.len(), "dialog closed"),
            Err(error) => tracing::warn!(?mode, %error, "dialog failed"),
        }
        outcome
    }
}

pub fn register(app: &mut Builder, config: DialogsConfig) -> DialogsHandle {
    let storage_dir = config
        .storage_dir
        .or_else(|| Some(app.config().data_dir.clone()));
    let handle = DialogsHandle {
        storage_dir,
        window: config.window,
        runner: config.runner,
        open_lock: Arc::new(Mutex::new(())),
    };
    app.provide(handle.clone());
    rpc::register_methods(app);
    handle
}
