pub mod align;
mod audio;
mod auto;
pub mod load_probe;
pub mod manifest;
mod models;
pub mod ort_bridge;
mod priority;
mod queue;
mod rpc;
pub mod tokenize;
pub mod types;
pub mod viterbi;
mod word_format;

#[cfg(test)]
mod viterbi_tests;
#[cfg(test)]
mod word_format_tests;

use std::path::PathBuf;
use std::sync::Arc;

use sc_app::{Builder, Change};
use sc_auth::Auth;
use sc_cache::Cache;
use sc_local::Local;
use sc_lyrics::Lyrics;
use sc_net::Net;
use scd_settings::DesktopSettingsHandle;
use tokio::sync::broadcast::error::RecvError;
use tokio::task::AbortHandle;

use crate::manifest::active_spec;
use crate::models::ModelManager;
use crate::ort_bridge::SessionCache;
use crate::queue::Coordinator;

pub use types::{
    JOBS_KEY, LyricsAlignActiveJob, LyricsAlignAutoPausedReason, LyricsAlignCancelArgs,
    LyricsAlignError, LyricsAlignErrorKind, LyricsAlignJobsView, LyricsAlignLoad,
    LyricsAlignModelDownloadArgs, LyricsAlignModelError, LyricsAlignModelState,
    LyricsAlignModelView, LyricsAlignNotice, LyricsAlignObserveArgs, LyricsAlignPhase,
    LyricsAlignUrnArgs, MODEL_KEY, NOTICE_EVENT,
};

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

#[derive(Clone)]
pub struct LyricsAlignHandle {
    models: Arc<ModelManager>,
    coordinator: Arc<Coordinator>,
}

impl LyricsAlignHandle {
    pub fn model_download(&self, auto_start_urn: Option<String>) -> Result<(), String> {
        self.models.start_download(auto_start_urn)
    }

    pub fn model_cancel(&self) {
        self.models.cancel_download();
    }

    pub fn model_delete(&self) -> Result<(), String> {
        self.coordinator.cancel(None);
        self.models.delete_model()
    }

    pub fn start(&self, urn: String) {
        self.coordinator.enqueue_manual(urn);
    }

    pub fn cancel(&self, urn: Option<String>) {
        self.coordinator.cancel(urn);
    }

    pub fn observe(&self, urn: Option<String>) {
        self.coordinator.observe(urn);
    }

    pub fn pending_auto_start_urn(&self) -> Option<String> {
        self.models.pending_auto_start_urn()
    }

    pub fn shutdown(&self) {
        self.models.cancel_download();
        self.coordinator.shutdown();
    }
}

pub fn register(app: &mut Builder, deps: Deps) -> (LyricsAlignHandle, Vec<AbortHandle>) {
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
        models,
        coordinator: coordinator.clone(),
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
