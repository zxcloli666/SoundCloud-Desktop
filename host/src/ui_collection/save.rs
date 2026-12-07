use std::collections::HashSet;
use std::sync::{Arc, Mutex, PoisonError};

use sc_app::{App, Builder};
use sc_cache::{BulkView, Cache, ExportFormat, PlaybackQuality};
use sc_library::{CollectionExport, ExportStatus};
use sc_rpc::RpcError;

pub use super::bulk::{has_offline_copy, preload_hover_track, start_bulk_cache};
use super::types::{CollectionExportFormatArgs, CollectionSaveView};

const FALLBACK_TRACK_MS: u64 = 210_000;
const LARGE_COLLECTION: usize = 300;

#[derive(Clone)]
pub(crate) struct CollectionSaveState {
    export_format: Arc<Mutex<ExportFormat>>,
    preparing_scope: Arc<Mutex<Option<String>>>,
}

impl CollectionSaveState {
    pub(crate) fn new() -> Self {
        Self {
            export_format: Arc::new(Mutex::new(ExportFormat::M4a)),
            preparing_scope: Arc::new(Mutex::new(None)),
        }
    }

    pub(crate) fn export_format(&self) -> ExportFormat {
        *self
            .export_format
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn set_export_format(&self, format: ExportFormat) {
        *self
            .export_format
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = format;
    }

    pub(crate) fn preparing_scope(&self) -> Option<String> {
        self.preparing_scope
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    pub(crate) fn set_preparing_scope(&self, scope: Option<String>) {
        *self
            .preparing_scope
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = scope;
    }
}

pub fn register(app: &mut Builder) {
    app.provide(CollectionSaveState::new());
    app.method("ui.collection_set_export_format", set_export_format);
}

async fn set_export_format(
    app: App,
    args: CollectionExportFormatArgs,
) -> Result<ExportFormat, RpcError> {
    app.state::<CollectionSaveState>()
        .set_export_format(args.format);
    crate::ui_playlist::sync_save(&app);
    crate::ui_album::sync_save(&app);
    Ok(args.format)
}

fn bytes_per_sec(quality: PlaybackQuality) -> u64 {
    match quality {
        PlaybackQuality::Sq => 20_000,
        PlaybackQuality::Hq => 24_000,
        PlaybackQuality::Uq => 32_000,
    }
}

pub fn estimate_bytes(durations_ms: &[u64], total: usize, quality: PlaybackQuality) -> u64 {
    if total == 0 {
        return 0;
    }
    let known: u64 = durations_ms.iter().copied().sum();
    let avg = if !durations_ms.is_empty() && known > 0 {
        known / durations_ms.len() as u64
    } else {
        FALLBACK_TRACK_MS
    };
    let missing = total.saturating_sub(durations_ms.len()) as u64;
    let total_ms = known + missing * avg;
    (total_ms / 1000) * bytes_per_sec(quality)
}

#[allow(clippy::too_many_arguments)]
pub fn build_save_view(
    app: &App,
    scope: &str,
    export_scope: &str,
    title: &str,
    urns: &[String],
    total: usize,
    durations_ms: &[u64],
    mp3_supported: bool,
) -> CollectionSaveView {
    let store = app.store();
    let cache = app.state::<Cache>();
    let save_state = app.state::<CollectionSaveState>();
    let mut seen = HashSet::new();
    let mut saved = 0usize;
    for urn in urns {
        if seen.insert(urn.as_str()) && cache.is_pinned(urn) {
            saved += 1;
        }
    }

    let bulk_active = store
        .get(sc_cache::BULK_KEY)
        .and_then(|s| serde_json::from_value::<BulkView>((*s.value).clone()).ok())
        .and_then(|v| v.active);
    let preparing_scope = save_state.preparing_scope();
    let preparing_here = preparing_scope.as_deref() == Some(scope);
    let active_here = bulk_active.as_ref().is_some_and(|b| b.scope == scope);
    let caching = active_here || preparing_here;
    let cache_busy = (bulk_active.is_some() || preparing_scope.is_some()) && !caching;
    let (cache_done, cache_total, cache_failed, cache_skipped) = if active_here {
        let b = bulk_active.as_ref().unwrap();
        (
            b.done as usize,
            b.total as usize,
            b.failed as usize,
            b.skipped as usize,
        )
    } else {
        (0, 0, 0, 0)
    };
    let cache_preparing = preparing_here || (active_here && cache_total == 0);

    let export_job = store
        .get(sc_library::EXPORT_KEY)
        .and_then(|s| serde_json::from_value::<Option<CollectionExport>>((*s.value).clone()).ok())
        .flatten();
    let export_running = export_job
        .as_ref()
        .is_some_and(|job| matches!(job.status, ExportStatus::Preparing | ExportStatus::Running));
    let export_active = export_running
        && export_job
            .as_ref()
            .is_some_and(|job| job.scope == export_scope);
    let export_busy = export_running && !export_active;
    let (
        export_cancelling,
        export_preparing,
        export_done,
        export_total,
        export_failed,
        export_skipped,
    ) = if export_active {
        let job = export_job.as_ref().unwrap();
        (
            job.cancelling,
            job.status == ExportStatus::Preparing,
            job.done,
            job.total,
            job.failed,
            job.skipped,
        )
    } else {
        (false, false, 0, 0, 0, 0)
    };

    let chosen_format = save_state.export_format();
    let export_format = if chosen_format == ExportFormat::Mp3 && !mp3_supported {
        ExportFormat::M4a
    } else {
        chosen_format
    };

    let count = total.max(urns.len());
    CollectionSaveView {
        scope: scope.to_owned(),
        title: title.to_owned(),
        total: count,
        saved,
        estimated_bytes: estimate_bytes(durations_ms, count, crate::prefs::requested_quality(app)),
        large_collection: count > LARGE_COLLECTION,
        caching,
        cache_preparing,
        cache_busy,
        cache_done,
        cache_total,
        cache_failed,
        cache_skipped,
        export_active,
        export_busy,
        export_cancelling,
        export_preparing,
        export_done,
        export_total,
        export_failed,
        export_skipped,
        export_format,
        mp3_supported,
    }
}
