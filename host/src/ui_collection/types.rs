use sc_library::TrackRating;
use serde::Serialize;
use ts_rs::TS;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CollectionTrackItem {
    pub key: String,
    pub urn: String,
    pub title: String,
    pub artist: String,
    pub artist_urn: Option<String>,
    pub album_id: Option<String>,
    pub cover_raw: Option<String>,
    #[ts(type = "number")]
    pub duration_ms: u64,
    #[ts(type = "number | null")]
    pub plays: Option<u64>,
    #[ts(type = "number | null")]
    pub likes: Option<u64>,
    pub genre_color: Option<String>,
    pub rating: Option<TrackRating>,
    pub has_video: bool,
    pub locked: bool,
    pub wanted: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CollectionPlayView {
    pub playing_from: bool,
    pub paused_from: bool,
    #[ts(type = "number | null")]
    pub active_index: Option<usize>,
    #[ts(type = "number")]
    pub total: usize,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CollectionLikeView {
    pub urn: Option<String>,
    pub liked: bool,
    #[ts(type = "number | null")]
    pub count: Option<u64>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CollectionSaveView {
    pub scope: String,
    pub title: String,
    #[ts(type = "number")]
    pub total: usize,
    #[ts(type = "number")]
    pub saved: usize,
    #[ts(type = "number")]
    pub estimated_bytes: u64,
    pub caching: bool,
    pub cache_busy: bool,
    #[ts(type = "number")]
    pub cache_done: usize,
    #[ts(type = "number")]
    pub cache_total: usize,
    #[ts(type = "number")]
    pub cache_failed: usize,
    pub export_active: bool,
    pub export_busy: bool,
    pub export_cancelling: bool,
    pub export_preparing: bool,
    #[ts(type = "number")]
    pub export_done: usize,
    #[ts(type = "number")]
    pub export_total: usize,
    #[ts(type = "number")]
    pub export_failed: usize,
    pub mp3_supported: bool,
}
