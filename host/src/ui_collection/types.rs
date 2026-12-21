use sc_cache::ExportFormat;
use sc_library::TrackRating;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct CollectionTrackItem {
    pub key: String,
    pub urn: String,
    pub title: String,
    pub artist: String,
    pub artist_urn: Option<String>,
    pub artist_route: Option<String>,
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
    pub wanted: bool,
    pub release_year: Option<u32>,
    pub release_date: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct CollectionPlayView {
    pub playing_from: bool,
    pub paused_from: bool,
    #[ts(type = "number | null")]
    pub active_index: Option<usize>,
    #[ts(type = "number")]
    pub total: usize,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct CollectionLikeView {
    pub urn: Option<String>,
    pub liked: bool,
    #[ts(type = "number | null")]
    pub count: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct CollectionExportFormatArgs {
    pub format: ExportFormat,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct CollectionSaveView {
    pub scope: String,
    pub title: String,
    #[ts(type = "number")]
    pub total: usize,
    #[ts(type = "number")]
    pub saved: usize,
    #[ts(type = "number")]
    pub estimated_bytes: u64,
    pub large_collection: bool,
    pub caching: bool,
    pub cache_preparing: bool,
    pub cache_busy: bool,
    #[ts(type = "number")]
    pub cache_done: usize,
    #[ts(type = "number")]
    pub cache_total: usize,
    #[ts(type = "number")]
    pub cache_failed: usize,
    #[ts(type = "number")]
    pub cache_skipped: usize,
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
    #[ts(type = "number")]
    pub export_skipped: usize,
    pub export_format: ExportFormat,
    pub mp3_supported: bool,
}

impl Default for CollectionSaveView {
    fn default() -> Self {
        Self {
            scope: String::new(),
            title: String::new(),
            total: 0,
            saved: 0,
            estimated_bytes: 0,
            large_collection: false,
            caching: false,
            cache_preparing: false,
            cache_busy: false,
            cache_done: 0,
            cache_total: 0,
            cache_failed: 0,
            cache_skipped: 0,
            export_active: false,
            export_busy: false,
            export_cancelling: false,
            export_preparing: false,
            export_done: 0,
            export_total: 0,
            export_failed: 0,
            export_skipped: 0,
            export_format: ExportFormat::M4a,
            mp3_supported: false,
        }
    }
}
