use sc_cache::Ask;
use sc_library::{LinkFailure, SearchLayout, SearchMode, SearchView, TrackRating, Trouble};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const UI_SEARCH_HEADER_KEY: &str = "ui.search_header";
pub const UI_SEARCH_STATE_KEY: &str = "ui.search_state";
pub const UI_SEARCH_TRACKS_KEY: &str = "ui.search_tracks";
pub const UI_SEARCH_LYRICS_KEY: &str = "ui.search_lyrics";
pub const UI_SEARCH_STRIPS_KEY: &str = "ui.search_strips";
pub const UI_SEARCH_COLLECTIONS_KEY: &str = "ui.search_collections";
pub const UI_SEARCH_MOMENTS_KEY: &str = "ui.search_moments";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum SearchResultKind {
    #[default]
    Tracks,
    Albums,
    Playlists,
    Artists,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum SearchLinkStatus {
    Resolving,
    Resolved,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct SearchLinkView {
    pub display: String,
    pub status: SearchLinkStatus,
    pub route: Option<String>,
    pub failure: Option<LinkFailure>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct SearchGenreChip {
    pub key: String,
    pub label: String,
    pub color: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct SearchHeaderView {
    pub mode: SearchMode,
    pub view: SearchView,
    pub layout: SearchLayout,
    pub kind: SearchResultKind,
    pub query: String,
    pub searching: bool,
    pub link: Option<SearchLinkView>,
    pub history: Vec<String>,
    pub genres: Vec<SearchGenreChip>,
    pub preview_covers: Vec<Option<String>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum SearchEntityKind {
    Artist,
    User,
    Playlist,
    Album,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct SearchEntityChip {
    pub key: String,
    pub id: String,
    pub kind: SearchEntityKind,
    pub label: String,
    pub sub: Option<String>,
    pub image_raw: Option<String>,
    pub round: bool,
    pub route: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct SearchTrackItem {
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
    pub rating: Option<TrackRating>,
    pub has_video: bool,
    pub matched_line: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum SearchCollectionKind {
    Album,
    Playlist,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct SearchCollectionItem {
    pub key: String,
    pub kind: SearchCollectionKind,
    pub id: String,
    pub title: String,
    pub author: String,
    pub cover_raw: Option<String>,
    pub route: String,
    #[ts(type = "number | null")]
    pub track_count: Option<u64>,
    #[ts(type = "number | null")]
    pub year: Option<u32>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct SearchStateView {
    pub mode: SearchMode,
    pub query: String,
    pub layout: SearchLayout,
    pub kind: SearchResultKind,
    pub empty: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct SearchTracksView {
    pub mode: SearchMode,
    #[ts(type = "`ui_selection:${string}` | null")]
    pub selection_key: Option<String>,
    pub query: String,
    pub layout: SearchLayout,
    pub tracks: Vec<SearchTrackItem>,
    pub loading: bool,
    pub fetching_more: bool,
    pub more: bool,
    pub error: Option<Trouble>,
    pub more_error: bool,
    pub vibe_preparing: bool,
    pub vibe_slow: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct SearchLyricsView {
    pub hits: Vec<SearchTrackItem>,
    pub more: bool,
    pub fetching_more: bool,
    pub error: bool,
    pub more_error: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct SearchStripsView {
    pub query: String,
    pub mode: SearchMode,
    pub chips: Vec<SearchEntityChip>,
    pub performer_chips: Vec<SearchEntityChip>,
    pub sc_user_chips: Vec<SearchEntityChip>,
    pub sc_album_chips: Vec<SearchEntityChip>,
    pub sc_playlist_chips: Vec<SearchEntityChip>,
    pub loading: bool,
    pub error: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct SearchCollectionsView {
    pub query: String,
    pub albums: Vec<SearchCollectionItem>,
    pub albums_loading: bool,
    pub albums_error: bool,
    pub playlists: Vec<SearchCollectionItem>,
    pub playlists_loading: bool,
    pub playlists_fetching_more: bool,
    pub playlists_more: bool,
    pub playlists_error: bool,
    pub playlists_more_error: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum SearchMomentsStatus {
    #[default]
    Loading,
    Ready,
    Empty,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct SearchMomentItem {
    pub urn: String,
    pub title: String,
    pub artist: String,
    pub artist_urn: Option<String>,
    pub artist_route: Option<String>,
    pub cover_raw: Option<String>,
    #[ts(type = "number")]
    pub duration_ms: u64,
    #[ts(type = "number")]
    pub start_ms: u64,
    #[ts(type = "number")]
    pub end_ms: u64,
    pub has_video: bool,
    #[serde(skip)]
    pub ask: Ask,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct SearchMomentsView {
    pub query: String,
    pub mode: SearchMode,
    pub status: SearchMomentsStatus,
    pub tracks: Vec<SearchMomentItem>,
    #[ts(type = "number")]
    pub index: usize,
    pub tail: bool,
    pub wave_busy: bool,
    pub tail_covers: Vec<Option<String>>,
    pub active_cover: Option<String>,
}
