use sc_cache::{CollectionKind, Stage, TranscoderState};
use sc_library::TrackRating;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const UI_OFFLINE_HEAD_KEY: &str = "ui.offline_head";
pub const UI_OFFLINE_FORGE_KEY: &str = "ui.offline_forge";
pub const UI_OFFLINE_STORAGE_KEY: &str = "ui.offline_storage";
pub const UI_OFFLINE_TOOLBAR_KEY: &str = "ui.offline_toolbar";
pub const UI_OFFLINE_COLLECTIONS_KEY: &str = "ui.offline_collections";
pub const UI_OFFLINE_LIST_KEY: &str = "ui.offline_list";
pub const OFFLINE_TRACK_FAMILY: &str = "offline_track:";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum OfflineSection {
    #[default]
    Likes,
    Downloaded,
    Playlists,
    Cached,
    Local,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum OfflineSortMode {
    #[default]
    Custom,
    Recent,
    Title,
    Artist,
    Duration,
    Size,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum OfflineFilterMode {
    #[default]
    All,
    Cached,
    Missing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum OfflineErrorCode {
    InventoryReadFailed,
    ClearCacheFailed,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(optional_fields = nullable)]
pub struct OfflineHeadView {
    pub loading: bool,
    pub error: Option<OfflineErrorCode>,
    pub cached_count: usize,
    pub liked_cached_count: usize,
    #[ts(type = "number")]
    pub total_bytes: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(optional_fields = nullable)]
pub struct OfflineForgeView {
    pub ffmpeg: TranscoderState,
    pub incoming: u32,
    #[ts(type = "number")]
    pub incoming_bytes: u64,
    pub transcoding: u32,
    pub transcoding_urns: Vec<String>,
    pub forging_title: Option<String>,
    pub clean: u32,
    #[ts(type = "number")]
    pub clean_bytes: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(optional_fields = nullable)]
pub struct OfflineStorageView {
    #[ts(type = "number")]
    pub total_bytes: u64,
    #[ts(type = "number")]
    pub liked_bytes: u64,
    #[ts(type = "number")]
    pub cache_bytes: u64,
    pub file_count: usize,
    pub liked_count: usize,
    pub liked_cached_count: usize,
    pub limit_mb: i32,
    pub clearing: bool,
    pub error: Option<OfflineErrorCode>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct OfflineToolbarView {
    pub section: OfflineSection,
    pub sort: OfflineSortMode,
    pub filter: OfflineFilterMode,
    pub query: String,
    pub likes_count: usize,
    pub downloaded_count: usize,
    pub cached_count: usize,
    pub playlists_count: usize,
    pub local_count: usize,
    pub playable_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(optional_fields = nullable)]
pub struct OfflineCollectionItem {
    pub scope: String,
    pub kind: CollectionKind,
    pub title: String,
    pub author: String,
    pub artwork_url: Option<String>,
    pub total: usize,
    pub saved_count: usize,
    #[ts(type = "number")]
    pub bytes: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(optional_fields = nullable)]
pub struct OfflineCollectionsView {
    pub open_scope: Option<String>,
    pub open_view: Option<OfflineCollectionItem>,
    pub items: Vec<OfflineCollectionItem>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(optional_fields = nullable)]
pub struct OfflineTrackItem {
    pub urn: String,
    pub title: String,
    pub artist: String,
    pub artist_urn: Option<String>,
    pub artist_route: Option<String>,
    pub artwork_raw: Option<String>,
    pub rating: Option<TrackRating>,
    pub has_video: bool,
    pub cached: bool,
    pub liked: bool,
    pub stage: Option<Stage>,
    pub forging: bool,
    pub truncated: bool,
    #[ts(type = "number")]
    pub bytes: u64,
    #[ts(type = "number")]
    pub duration_ms: u64,
    pub stub: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(optional_fields = nullable)]
pub struct OfflineTrackListView {
    pub section: OfflineSection,
    #[ts(type = "`ui_selection:${string}` | null")]
    pub selection_key: Option<String>,
    pub open_scope: Option<String>,
    pub sortable: bool,
    pub likes_section: bool,
    pub items: Vec<String>,
    pub total: usize,
}
