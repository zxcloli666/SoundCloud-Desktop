use sc_app::Store;
use sc_cache::{BulkPhase, BulkView, ExportFormat};
use sc_library::{CollectionExport, ExportStatus};

use super::inputs::{
    ImportStateIn, ImportSyncIn, LocalImportIn, PlayerSleepIn, RoomStateIn, StorageLocationIn,
    SyncViewIn, UpdatePhaseIn, UpdaterStatusIn, base_item, build_upload, non_empty, progress_ratio,
    read_slice,
};
use super::types::{ActivityItem, ActivityKind, ActivityStatus, ActivityTone, ActivityView};

pub(super) fn build_sync_item(sync: SyncViewIn) -> Option<(ActivityItem, bool)> {
    if sync.phase == "synced" {
        return None;
    }
    let mut item = base_item(ActivityKind::Sync);
    let mut is_error = false;
    match sync.phase.as_str() {
        "syncing" => {
            item.status = ActivityStatus::Active;
            item.tone = ActivityTone::Info;
            item.pending = sync.status.map_or(0, |s| s.pending_count);
            item.ratio = Some(0.0);
            item.indeterminate = true;
        }
        "delayed" => {
            item.status = ActivityStatus::Waiting;
            item.tone = ActivityTone::Warn;
            item.pending = sync.status.map_or(0, |s| {
                if s.delayed_count > 0 {
                    s.delayed_count
                } else {
                    s.pending_count
                }
            });
        }
        "failed" => {
            item.status = ActivityStatus::Waiting;
            item.tone = ActivityTone::Warn;
            item.pending = sync.failed_only;
            item.ratio = Some(0.0);
            item.indeterminate = true;
        }
        "relogin" => {
            is_error = true;
            item.status = ActivityStatus::Error;
            item.tone = ActivityTone::Warn;
            item.ratio = Some(1.0);
        }
        _ => {
            is_error = true;
            item.status = ActivityStatus::Error;
            item.tone = ActivityTone::Danger;
            item.pending = sync.status.map_or(0, |s| s.dead_count);
            item.ratio = Some(1.0);
            item.can_retry = true;
        }
    }
    Some((item, is_error))
}

pub fn build_activity(store: &Store) -> ActivityView {
    let mut items = Vec::new();
    let mut has_error = false;
    let mut lead_ratio: Option<f64> = None;
    let mut lead_pct: Option<u32> = None;

    if let Some(bulk) = read_slice::<BulkView>(store, sc_cache::BULK_KEY).and_then(|v| v.active)
        && matches!(bulk.phase, BulkPhase::Start | BulkPhase::Progress)
        && bulk.total > 0
    {
        let done = u64::from(bulk.done);
        let total = u64::from(bulk.total);
        let (ratio, pct) = progress_ratio(done, total);
        lead_ratio = ratio;
        lead_pct = pct;
        let mut item = base_item(ActivityKind::Bulk);
        item.done = done;
        item.total = Some(total);
        item.failed = u64::from(bulk.failed);
        item.skipped = u64::from(bulk.skipped);
        item.ratio = ratio;
        item.pct = pct;
        item.can_cancel = true;
        items.push(item);
    }

    if let Some((item, is_error)) =
        read_slice::<SyncViewIn>(store, sc_library::SYNC_KEY).and_then(build_sync_item)
    {
        has_error |= is_error;
        items.push(item);
    }

    if let Some(imp) = read_slice::<ImportStateIn>(store, sc_import::STATE_KEY)
        && matches!(imp.phase.as_str(), "running" | "saving" | "stopping")
    {
        let (done, total) = if imp.phase == "saving" {
            (imp.save_done, imp.save_total)
        } else {
            imp.progress.map_or((0, 0), |p| (p.current, p.total))
        };
        let (ratio, pct) = progress_ratio(done, total);
        if lead_ratio.is_none() && total > 0 {
            lead_ratio = ratio;
            lead_pct = pct;
        }
        let mut item = base_item(ActivityKind::Import);
        item.done = done;
        item.total = (total > 0).then_some(total);
        item.ratio = ratio;
        item.pct = pct;
        item.indeterminate = total == 0;
        item.can_cancel = true;
        items.push(item);
    }

    if let Some(sync) = read_slice::<ImportSyncIn>(store, sc_import::SYNC_KEY)
        && let Some(running) = sync.running
    {
        let title = sync
            .entries
            .into_iter()
            .find(|e| e.id == running)
            .and_then(|e| non_empty(Some(e.title)));
        let mut item = base_item(ActivityKind::AutoSync);
        item.title = title;
        item.indeterminate = true;
        items.push(item);
    }

    if let Some(upload) = build_upload(store) {
        items.push(upload);
    }

    if let Some(exp) =
        read_slice::<Option<CollectionExport>>(store, sc_library::EXPORT_KEY).flatten()
        && matches!(exp.status, ExportStatus::Preparing | ExportStatus::Running)
    {
        let done = exp.done as u64;
        let total = exp.total as u64;
        let (ratio, pct) = progress_ratio(done, total);
        if lead_ratio.is_none() && total > 0 {
            lead_ratio = ratio;
            lead_pct = pct;
        }
        let preparing = exp.status == ExportStatus::Preparing;
        let mut item = base_item(ActivityKind::Export);
        item.status = if exp.cancelling {
            ActivityStatus::Stopping
        } else if preparing {
            ActivityStatus::Preparing
        } else {
            ActivityStatus::Active
        };
        item.subtitle = non_empty(Some(exp.title));
        item.badge = Some(match exp.format {
            ExportFormat::M4a => "M4A".to_owned(),
            ExportFormat::Mp3 => "MP3".to_owned(),
        });
        item.done = done;
        item.total = (total > 0).then_some(total);
        item.failed = exp.failed as u64;
        item.skipped = exp.skipped as u64;
        item.ratio = ratio;
        item.pct = pct;
        item.indeterminate = preparing || total == 0;
        item.can_cancel = !exp.cancelling;
        items.push(item);
    }

    if let Some(scan) = read_slice::<LocalImportIn>(store, sc_local::IMPORT_KEY)
        .and_then(|l| l.scanning)
        .filter(|s| s.total > 0)
    {
        let (ratio, pct) = progress_ratio(scan.done, scan.total);
        let mut item = base_item(ActivityKind::Scan);
        item.done = scan.done;
        item.total = Some(scan.total);
        item.ratio = ratio;
        item.pct = pct;
        items.push(item);
    }

    if let Some(loc) = read_slice::<StorageLocationIn>(store, scd_storage::SLICE_KEY)
        && loc.relocating
        && let Some(progress) = loc.progress
    {
        let (ratio, pct) = progress_ratio(progress.files, progress.total_files);
        let mut item = base_item(ActivityKind::Relocate);
        item.done = progress.files;
        item.total = (progress.total_files > 0).then_some(progress.total_files);
        item.ratio = ratio;
        item.pct = pct;
        item.indeterminate = progress.total_files == 0;
        items.push(item);
    }

    if let Some(upd) = read_slice::<UpdaterStatusIn>(store, scd_updater::SLICE_KEY)
        && let UpdatePhaseIn::Downloading { done, total } = upd.phase
    {
        let (ratio, pct) = match total {
            Some(t) if t > 0 => progress_ratio(done, t),
            _ => (Some(0.0), None),
        };
        let mut item = base_item(ActivityKind::Update);
        item.tone = ActivityTone::Accent;
        item.done = done;
        item.total = total.filter(|&t| t > 0);
        item.ratio = ratio;
        item.pct = pct;
        item.indeterminate = item.total.is_none();
        items.push(item);
    }

    if let Some(model) =
        read_slice::<scd_lyrics_align::LyricsAlignModelView>(store, scd_lyrics_align::MODEL_KEY)
        && model.state == scd_lyrics_align::LyricsAlignModelState::Downloading
    {
        let (ratio, pct) = progress_ratio(model.done_bytes, model.size_bytes);
        if lead_ratio.is_none() && model.size_bytes > 0 {
            lead_ratio = ratio;
            lead_pct = pct;
        }
        let mut item = base_item(ActivityKind::LyricsModel);
        item.tone = ActivityTone::Accent;
        item.done = model.done_bytes;
        item.total = (model.size_bytes > 0).then_some(model.size_bytes);
        item.ratio = ratio;
        item.pct = pct;
        item.indeterminate = model.size_bytes == 0;
        item.can_cancel = true;
        items.push(item);
    }

    if let Some(active) =
        read_slice::<scd_lyrics_align::LyricsAlignJobsView>(store, scd_lyrics_align::JOBS_KEY)
            .and_then(|jobs| jobs.active)
    {
        let done = u64::from(active.percent);
        let (ratio, pct) = progress_ratio(done, 100);
        if lead_ratio.is_none() {
            lead_ratio = ratio;
            lead_pct = pct;
        }
        let mut item = base_item(ActivityKind::LyricsAlign);
        item.id = Some(active.urn);
        item.title = non_empty(active.title);
        item.done = done;
        item.total = Some(100);
        item.ratio = ratio;
        item.pct = pct;
        item.indeterminate = active.phase == scd_lyrics_align::LyricsAlignPhase::LoadingAudio;
        item.can_cancel = true;
        items.push(item);
    }

    if let Some(room) = read_slice::<RoomStateIn>(store, sc_rooms::STATE_KEY)
        && room.phase != "idle"
    {
        let mut item = base_item(ActivityKind::Room);
        item.title = non_empty(room.title).or_else(|| non_empty(room.code));
        item.online_count = room.online_count;
        item.can_cancel = true;
        items.push(item);
    }

    if let Some(sleep) = read_slice::<PlayerSleepIn>(store, sc_player::SLEEP_KEY)
        && let Some(kind) = sleep.kind
    {
        let mut item = base_item(ActivityKind::Sleep);
        item.sleep_kind = Some(kind);
        item.sleep_ends_at = sleep.ends_at;
        item.can_cancel = true;
        items.push(item);
    }

    let lead_kind = items
        .iter()
        .find(|i| !matches!(i.kind, ActivityKind::Room | ActivityKind::Sleep))
        .map(|i| i.kind);
    let total_count = items.len();
    ActivityView {
        items,
        lead_kind,
        lead_ratio,
        lead_pct,
        has_error,
        total_count,
    }
}
