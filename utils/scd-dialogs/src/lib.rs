mod filename;
#[cfg(any(target_os = "linux", test))]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
mod parent;
mod platform;
mod spec;
#[cfg(any(target_os = "windows", test))]
mod windows;

use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::Arc;

use sc_app::{FilePicker, OpenSpec, PickError, Picking, SaveSpec};
use tokio::sync::Mutex;

use crate::filename::enforce_extension;

pub use crate::parent::{RawParent, WindowRunner};
pub use crate::spec::{DialogFilter, DialogMode, DialogSpec};

pub type DialogFuture = Pin<Box<dyn Future<Output = Result<Vec<PathBuf>, PickError>> + Send>>;
pub type DialogRunner = Arc<dyn Fn(DialogSpec) -> DialogFuture + Send + Sync>;

#[derive(Clone, Default)]
pub struct DialogsConfig {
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
pub struct NativePicker {
    window: Option<WindowRunner>,
    runner: Option<DialogRunner>,
    open_lock: Arc<Mutex<()>>,
}

impl NativePicker {
    pub fn new(config: DialogsConfig) -> Self {
        Self {
            window: config.window,
            runner: config.runner,
            open_lock: Arc::new(Mutex::new(())),
        }
    }

    async fn run(&self, spec: DialogSpec) -> Result<Vec<PathBuf>, PickError> {
        let Ok(_guard) = self.open_lock.try_lock() else {
            tracing::debug!(mode = ?spec.mode, "rejected concurrent dialog request");
            return Err(PickError::Busy);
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

impl FilePicker for NativePicker {
    fn open(&self, spec: OpenSpec) -> Picking<Vec<PathBuf>> {
        let picker = self.clone();
        let spec = DialogSpec::open(spec);
        Box::pin(async move {
            let multiple = spec.mode.is_multiple();
            let mut paths = picker.run(spec).await?;
            if !multiple {
                paths.truncate(1);
            }
            Ok(paths)
        })
    }

    fn save(&self, spec: SaveSpec) -> Picking<Option<PathBuf>> {
        let picker = self.clone();
        let spec = DialogSpec::save(spec);
        Box::pin(async move {
            let extensions = spec
                .filter
                .as_ref()
                .map(|filter| filter.extensions.clone())
                .unwrap_or_default();
            let path = picker.run(spec).await?.into_iter().next();
            Ok(path.map(|path| enforce_extension(path, &extensions)))
        })
    }
}
