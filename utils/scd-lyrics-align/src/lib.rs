#[cfg(not(target_os = "android"))]
pub mod align;
#[cfg(not(target_os = "android"))]
mod audio;
#[cfg(not(target_os = "android"))]
mod auto;
#[cfg(not(target_os = "android"))]
pub mod load_probe;
#[cfg(not(target_os = "android"))]
pub mod manifest;
#[cfg(not(target_os = "android"))]
mod models;
#[cfg(not(target_os = "android"))]
pub mod ort_bridge;
#[cfg(not(target_os = "android"))]
mod priority;
#[cfg(not(target_os = "android"))]
mod queue;
#[cfg(not(target_os = "android"))]
mod rpc;
#[cfg(not(target_os = "android"))]
pub mod tokenize;
pub mod types;
#[cfg(not(target_os = "android"))]
pub mod viterbi;
#[cfg(not(target_os = "android"))]
mod word_format;

#[cfg(all(test, not(target_os = "android")))]
mod viterbi_tests;
#[cfg(all(test, not(target_os = "android")))]
mod word_format_tests;

use std::path::PathBuf;
#[cfg(not(target_os = "android"))]
use std::sync::Arc;

use sc_app::Builder;
#[cfg(not(target_os = "android"))]
use sc_app::Change;
use sc_auth::Auth;
use sc_cache::Cache;
use sc_local::Local;
use sc_lyrics::Lyrics;
use sc_net::Net;
use scd_settings::DesktopSettingsHandle;
use tokio::task::AbortHandle;

#[cfg(not(target_os = "android"))]
use tokio::sync::broadcast::error::RecvError;

pub use types::{
    JOBS_KEY, LyricsAlignActiveJob, LyricsAlignAutoPausedReason, LyricsAlignCancelArgs,
    LyricsAlignError, LyricsAlignErrorKind, LyricsAlignJobsView, LyricsAlignLoad,
    LyricsAlignModelDownloadArgs, LyricsAlignModelError, LyricsAlignModelState,
    LyricsAlignModelView, LyricsAlignNotice, LyricsAlignObserveArgs, LyricsAlignPhase,
    LyricsAlignUrnArgs, MODEL_KEY, NOTICE_EVENT,
};

#[cfg(not(target_os = "android"))]
const MODELS_DIR: &str = "lyrics-models";

pub struct Deps {
    pub net: Net,
    pub auth: Auth,
    pub cache: Cache,
    pub local: Local,
    pub lyrics: Lyrics,
    pub desktop: DesktopSettingsHandle,
    pub storage_base: String,
    pub models_root: Option<PathBuf>,
}

#[cfg(not(target_os = "android"))]
struct Inner {
    models: Arc<crate::models::ModelManager>,
    coordinator: Arc<crate::queue::Coordinator>,
}

/// The handle exists on every platform, but a disabled or Android build keeps
/// it without an aligned engine so no local ONNX model code is started.
#[derive(Clone, Default)]
pub struct LyricsAlignHandle {
    #[cfg(not(target_os = "android"))]
    inner: Option<Arc<Inner>>,
}

impl LyricsAlignHandle {
    pub fn model_download(&self, auto_start_urn: Option<String>) -> Result<(), String> {
        #[cfg(not(target_os = "android"))]
        if let Some(inner) = &self.inner {
            return inner.models.start_download(auto_start_urn);
        }
        let _ = auto_start_urn;
        Err("local lyrics alignment is unavailable".to_owned())
    }

    pub fn model_cancel(&self) {
        #[cfg(not(target_os = "android"))]
        if let Some(inner) = &self.inner {
            inner.models.cancel_download();
        }
    }

    pub fn model_delete(&self) -> Result<(), String> {
        #[cfg(not(target_os = "android"))]
        if let Some(inner) = &self.inner {
            inner.coordinator.cancel(None);
            return inner.models.delete_model();
        }
        Err("local lyrics alignment is unavailable".to_owned())
    }

    pub fn start(&self, urn: String) {
        #[cfg(not(target_os = "android"))]
        if let Some(inner) = &self.inner {
            inner.coordinator.enqueue_manual(urn);
        } else {
            let _ = urn;
        }
        #[cfg(target_os = "android")]
        let _ = urn;
    }

    pub fn cancel(&self, urn: Option<String>) {
        #[cfg(not(target_os = "android"))]
        if let Some(inner) = &self.inner {
            inner.coordinator.cancel(urn);
        } else {
            let _ = urn;
        }
        #[cfg(target_os = "android")]
        let _ = urn;
    }

    pub fn observe(&self, urn: Option<String>) {
        #[cfg(not(target_os = "android"))]
        if let Some(inner) = &self.inner {
            inner.coordinator.observe(urn);
        } else {
            let _ = urn;
        }
        #[cfg(target_os = "android")]
        let _ = urn;
    }

    pub fn pending_auto_start_urn(&self) -> Option<String> {
        #[cfg(not(target_os = "android"))]
        if let Some(inner) = &self.inner {
            return inner.models.pending_auto_start_urn();
        }
        None
    }

    pub fn shutdown(&self) {
        #[cfg(not(target_os = "android"))]
        if let Some(inner) = &self.inner {
            inner.models.cancel_download();
            inner.coordinator.shutdown();
        }
    }
}

pub fn register_disabled(app: &mut Builder) -> (LyricsAlignHandle, Vec<AbortHandle>) {
    let _ = app.slice(MODEL_KEY, LyricsAlignModelView::default());
    let _ = app.slice(JOBS_KEY, LyricsAlignJobsView::default());
    let handle = LyricsAlignHandle::default();
    app.provide(handle.clone());
    (handle, Vec::new())
}

#[cfg(not(target_os = "android"))]
pub fn register(app: &mut Builder, deps: Deps) -> (LyricsAlignHandle, Vec<AbortHandle>) {
    use crate::manifest::active_spec;
    use crate::models::ModelManager;
    use crate::ort_bridge::SessionCache;
    use crate::queue::Coordinator;
    use std::sync::Arc;

    let model_slice = app.slice(MODEL_KEY, LyricsAlignModelView::default());
    let jobs_slice = app.slice(JOBS_KEY, LyricsAlignJobsView::default());
    let notice = app.event(NOTICE_EVENT);
    let sessions = Arc::new(SessionCache::default());
    let root = deps
        .models_root
        .unwrap_or_else(|| app.config().data_dir.join(MODELS_DIR));
    let rt = app.runtime().clone();
    let models = ModelManager::new(
        root,
        &deps.storage_base,
        deps.net,
        rt.clone(),
        active_spec(),
        model_slice,
        notice.clone(),
        sessions.clone(),
    );
    let coordinator = Coordinator::new(
        models.clone(),
        sessions,
        jobs_slice,
        notice,
        app.store().clone(),
        deps.auth,
        deps.cache,
        deps.local,
        deps.lyrics,
        deps.desktop,
    );
    let coord_on_ready = coordinator.clone();
    models.set_on_ready(Arc::new(move |urn| {
        coord_on_ready.enqueue_manual(urn);
    }));

    let handle = LyricsAlignHandle {
        inner: Some(Arc::new(Inner {
            models,
            coordinator: coordinator.clone(),
        })),
    };
    app.provide(handle.clone());
    rpc::register_methods(app);

    let worker = rt.spawn(coordinator.clone().run()).abort_handle();
    let bus_coord = coordinator;
    let mut bus = app.store().bus().subscribe();
    let watcher = rt
        .spawn(async move {
            loop {
                match bus.recv().await {
                    Ok(Change::Slice(changed)) if is_watch_key(&changed.key) => {
                        bus_coord.notify();
                    }
                    Err(RecvError::Lagged(_)) => bus_coord.notify(),
                    Err(RecvError::Closed) => return,
                    Ok(_) => {}
                }
            }
        })
        .abort_handle();
    (handle, vec![worker, watcher])
}

#[cfg(not(target_os = "android"))]
fn is_watch_key(key: &str) -> bool {
    matches!(
        key,
        "ui.lyrics_panel"
            | "ui.track_lyrics"
            | "player.now"
            | scd_settings::SLICE_KEY
            | sc_auth::SLICE_KEY
            | MODEL_KEY
    ) || key.starts_with(sc_lyrics::FAMILY)
}

#[cfg(target_os = "android")]
pub fn register(app: &mut Builder, _deps: Deps) -> (LyricsAlignHandle, Vec<AbortHandle>) {
    register_disabled(app)
}
