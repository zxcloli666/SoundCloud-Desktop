use sc_library::{CoverChange, Delivery, GenreShare, TrackRating, WaitKind, WaitLane};
use sc_settings::TrackSort;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::ui_collection::CollectionTrackItem;
use crate::ui_library::{GenreCountItem, LibraryNoticeKind, LibraryPlaylistItem};

pub const UI_PLAYLIST_HERO_KEY: &str = "ui.playlist_hero";
pub const UI_PLAYLIST_LIKE_KEY: &str = "ui.playlist_like";
pub const UI_PLAYLIST_PLAY_KEY: &str = "ui.playlist_play";
pub const UI_PLAYLIST_CURATOR_KEY: &str = "ui.playlist_curator";
pub const UI_PLAYLIST_LEDGER_KEY: &str = "ui.playlist_ledger";
pub const UI_PLAYLIST_RIBBON_KEY: &str = "ui.playlist_ribbon";
pub const UI_PLAYLIST_TRACKS_KEY: &str = "ui.playlist_tracks";
pub const UI_PLAYLIST_MORE_KEY: &str = "ui.playlist_more";
pub const UI_PLAYLIST_SAVE_KEY: &str = "ui.playlist_save";

#[derive(Debug, Clone, Default, PartialEq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct PlaylistHeroView {
    pub urn: String,
    pub loaded: bool,
    pub loading: bool,
    pub fetching: bool,
    pub error: Option<String>,
    pub offline_copy: bool,
    pub title: String,
    pub kind_key: String,
    pub sharing: Option<String>,
    pub is_owner: bool,
    pub is_pinned: bool,
    pub covers: Vec<String>,
    #[ts(type = "number")]
    pub track_count: u64,
    #[ts(type = "number")]
    pub duration_ms: u64,
    pub last_modified: Option<String>,
    pub label_name: Option<String>,
    pub permalink_url: Option<String>,
    pub genres: Vec<GenreShare>,
    pub delivery: Option<Delivery>,
    pub cover_change: Option<CoverChange>,
    pub can_arrange: bool,
    pub can_share: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct PlaylistCuratorView {
    pub urn: String,
    pub username: String,
    pub avatar_raw: Option<String>,
    #[ts(type = "number | null")]
    pub followers: Option<u64>,
    #[ts(type = "number | null")]
    pub track_count: Option<u64>,
    pub is_owner: bool,
    pub followed: bool,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct PlaylistLedgerView {
    #[ts(type = "number")]
    pub track_count: u64,
    #[ts(type = "number")]
    pub duration_ms: u64,
    #[ts(type = "number")]
    pub distinct_artists: u64,
    #[ts(type = "number")]
    pub distinct_genres: u64,
    pub year_from: Option<u32>,
    pub year_to: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct RibbonBar {
    #[ts(type = "number")]
    pub index: usize,
    pub urn: String,
    pub title: String,
    pub height: f64,
    pub color: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct PlaylistRibbonView {
    pub urn: String,
    #[ts(type = "number")]
    pub total_tracks: usize,
    pub playing: bool,
    pub paused: bool,
    #[ts(type = "number | null")]
    pub active_index: Option<usize>,
    pub bars: Vec<RibbonBar>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum PlaylistNoticeKind {
    Syncing,
    Stalled,
    Refused,
    Failed,
    Unavailable,
    Partial,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct PlaylistNoticeView {
    pub kind: PlaylistNoticeKind,
    pub waiting: Option<WaitKind>,
    pub lane: Option<WaitLane>,
    #[ts(type = "number | null")]
    pub ahead: Option<u64>,
    #[ts(type = "number | null")]
    pub eta_seconds: Option<u64>,
    pub error_code: Option<String>,
    pub queued_since: Option<String>,
    #[ts(type = "number | null")]
    pub waiting_since: Option<u64>,
    #[ts(type = "number | null")]
    pub long_at: Option<u64>,
    #[ts(type = "number")]
    pub retry_at: u64,
    #[ts(type = "number")]
    pub wait_at: u64,
    #[ts(type = "number | null")]
    pub synced_items: Option<u64>,
    #[ts(type = "number")]
    pub shown: usize,
    #[ts(type = "number")]
    pub total: u64,
    pub owned: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct PlaylistTracksView {
    pub urn: String,
    #[ts(type = "`ui_selection:${string}` | null")]
    pub selection_key: Option<String>,
    pub loading: bool,
    pub more: bool,
    pub fetching_more: bool,
    pub sort: TrackSort,
    pub query: String,
    pub genres: Vec<String>,
    pub available_genres: Vec<GenreCountItem>,
    pub searching: bool,
    #[ts(type = "number")]
    pub total_loaded: usize,
    pub reorderable: bool,
    pub can_save_order: bool,
    pub is_owner: bool,
    pub tracks: Vec<CollectionTrackItem>,
    pub notice: Option<PlaylistNoticeView>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct PlaylistMoreView {
    pub curator_name: String,
    pub playlists: Vec<LibraryPlaylistItem>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct PlaylistDuplicateItem {
    #[ts(type = "number")]
    pub index: usize,
    pub urn: String,
    pub title: String,
    pub artist: String,
    pub cover_raw: Option<String>,
    #[ts(type = "number")]
    pub duration_ms: u64,
    pub rating: Option<TrackRating>,
    pub has_video: bool,
    pub same_track: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct PlaylistDuplicateGroup {
    pub keep: PlaylistDuplicateItem,
    pub copies: Vec<PlaylistDuplicateItem>,
}

pub fn notice_kind_from_lib(kind: LibraryNoticeKind) -> PlaylistNoticeKind {
    match kind {
        LibraryNoticeKind::Syncing => PlaylistNoticeKind::Syncing,
        LibraryNoticeKind::Stalled => PlaylistNoticeKind::Stalled,
        LibraryNoticeKind::Refused => PlaylistNoticeKind::Refused,
        LibraryNoticeKind::Failed => PlaylistNoticeKind::Failed,
    }
}
