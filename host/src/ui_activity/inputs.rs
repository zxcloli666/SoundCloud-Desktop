use sc_app::Store;
use sc_player::SleepKind;
use serde::Deserialize;
use serde::de::DeserializeOwned;

use super::types::{ActivityItem, ActivityKind, ActivityStatus, ActivityTone};
use crate::ui_import::UI_UPLOAD_DIALOG_KEY;

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) struct SyncStatusIn {
    #[serde(default)]
    pub(crate) pending_count: u64,
    #[serde(default)]
    pub(crate) delayed_count: u64,
    #[serde(default)]
    pub(crate) dead_count: u64,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) struct SyncViewIn {
    pub(crate) phase: String,
    #[serde(default)]
    pub(crate) failed_only: u64,
    pub(crate) status: Option<SyncStatusIn>,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) struct ImportProgressIn {
    #[serde(default)]
    pub(crate) current: u64,
    #[serde(default)]
    pub(crate) total: u64,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) struct ImportStateIn {
    pub(crate) phase: String,
    pub(crate) progress: Option<ImportProgressIn>,
    #[serde(default)]
    pub(crate) save_done: u64,
    #[serde(default)]
    pub(crate) save_total: u64,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) struct ImportSyncEntryIn {
    pub(crate) id: String,
    #[serde(default)]
    pub(crate) title: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) struct ImportSyncIn {
    pub(crate) running: Option<String>,
    #[serde(default)]
    pub(crate) entries: Vec<ImportSyncEntryIn>,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
struct UploadDialogIn {
    active_id: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
struct UploadIn {
    phase: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    sent: u64,
    #[serde(default)]
    total: u64,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) struct LocalScanIn {
    #[serde(default)]
    pub(crate) done: u64,
    #[serde(default)]
    pub(crate) total: u64,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) struct LocalImportIn {
    pub(crate) scanning: Option<LocalScanIn>,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) struct StorageProgressIn {
    #[serde(default)]
    pub(crate) files: u64,
    #[serde(default)]
    pub(crate) total_files: u64,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) struct StorageLocationIn {
    #[serde(default)]
    pub(crate) relocating: bool,
    pub(crate) progress: Option<StorageProgressIn>,
}

#[derive(Deserialize)]
#[serde(tag = "name", rename_all = "snake_case")]
pub(crate) enum UpdatePhaseIn {
    Downloading {
        #[serde(default)]
        done: u64,
        total: Option<u64>,
    },
    #[serde(other)]
    Other,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) struct UpdaterStatusIn {
    pub(crate) phase: UpdatePhaseIn,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) struct RoomStateIn {
    pub(crate) phase: String,
    pub(crate) title: Option<String>,
    pub(crate) code: Option<String>,
    #[serde(default)]
    pub(crate) online_count: u64,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) struct PlayerSleepIn {
    pub(crate) kind: Option<SleepKind>,
    pub(crate) ends_at: Option<u64>,
}

pub(crate) fn read_slice<T: DeserializeOwned>(store: &Store, key: &str) -> Option<T> {
    store
        .get(key)
        .and_then(|s| serde_json::from_value((*s.value).clone()).ok())
}

pub(crate) fn progress_ratio(done: u64, total: u64) -> (Option<f64>, Option<u32>) {
    if total == 0 {
        return (Some(0.0), None);
    }
    let ratio = (done as f64 / total as f64).clamp(0.0, 1.0);
    let pct = ((done.saturating_mul(100)) / total).min(100) as u32;
    (Some(ratio), Some(pct))
}

pub(crate) fn base_item(kind: ActivityKind) -> ActivityItem {
    ActivityItem {
        kind,
        status: ActivityStatus::Active,
        tone: ActivityTone::Info,
        title: None,
        subtitle: None,
        badge: None,
        id: None,
        done: 0,
        total: None,
        failed: 0,
        skipped: 0,
        pending: 0,
        online_count: 0,
        ratio: None,
        pct: None,
        indeterminate: false,
        can_cancel: false,
        can_retry: false,
        sleep_kind: None,
        sleep_ends_at: None,
    }
}

pub(crate) fn non_empty(s: Option<String>) -> Option<String> {
    s.filter(|v| !v.trim().is_empty())
}

pub(crate) fn build_upload(store: &Store) -> Option<ActivityItem> {
    let dialog_id = read_slice::<UploadDialogIn>(store, UI_UPLOAD_DIALOG_KEY)
        .and_then(|d| d.active_id)
        .filter(|id| !id.is_empty());
    let list_id = read_slice::<Vec<String>>(store, sc_library::UPLOADS_KEY)
        .and_then(|mut ids| ids.drain(..).next())
        .filter(|id| !id.is_empty());
    let id = dialog_id.or(list_id)?;
    let key = format!("{}{id}", sc_library::UPLOAD_FAMILY);
    let up = read_slice::<UploadIn>(store, &key)?;
    if up.phase == "done" || up.phase == "cancelled" {
        return None;
    }
    let failed = up.phase == "failed";
    let (ratio, pct) = if failed {
        let p =
            (up.total > 0).then_some(((up.sent.saturating_mul(100)) / up.total).min(100) as u32);
        (Some(1.0), p)
    } else {
        progress_ratio(up.sent, up.total)
    };
    let mut item = base_item(ActivityKind::Upload);
    item.status = if failed {
        ActivityStatus::Error
    } else {
        ActivityStatus::Active
    };
    item.tone = if failed {
        ActivityTone::Danger
    } else {
        ActivityTone::Info
    };
    item.id = Some(id);
    item.title = non_empty(Some(up.title));
    item.done = up.sent;
    item.total = (up.total > 0).then_some(up.total);
    item.ratio = ratio;
    item.pct = pct;
    item.indeterminate = !failed && up.total == 0;
    item.can_cancel = true;
    item.can_retry = failed;
    Some(item)
}
