use sc_library::{GenreShare, Stats, StatsPeriod, SuperlikeQuota, TrackRating, WaitKind, WaitLane};
use sc_model::PlaylistKind;
use sc_settings::TrackSort;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const UI_LIBRARY_LAYOUT_KEY: &str = "ui.library_layout";
pub const UI_LIBRARY_HUB_KEY: &str = "ui.library_hub";
pub const UI_LIBRARY_COLLECTION_KEY: &str = "ui.library_collection";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum LibraryHubBlock {
    Fresh,
    Continue,
    Stats,
    Playlists,
    LikedPlaylists,
    LikedAlbums,
    Local,
    Artists,
    Superlikes,
    Likes,
    Dislikes,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum LibrarySection {
    Likes,
    Playlists,
    Following,
    History,
    Stats,
    Dislikes,
    Superlikes,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct LibraryLayoutView {
    pub authenticated: bool,
    pub validated: bool,
    pub online: bool,
    pub premium: bool,
    pub username: Option<String>,
    pub avatar_raw: Option<String>,
    pub blocks: Vec<LibraryHubBlock>,
    pub quick_pinned: Vec<LibrarySection>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct LibrarySoundprint {
    pub has_data: bool,
    pub spectrum: Vec<GenreShare>,
    pub tint: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct LibraryTrackItem {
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
    pub age: Option<String>,
    pub genre: Option<String>,
    pub rating: Option<TrackRating>,
    pub has_video: bool,
    pub superliked: bool,
    pub heard: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct GenreCountItem {
    pub name: String,
    #[ts(type = "number")]
    pub count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct LibraryPlaylistItem {
    pub urn: String,
    pub album_id: Option<String>,
    pub title: String,
    pub owner: String,
    pub cover_raw: Option<String>,
    #[ts(type = "number | null")]
    pub track_count: Option<u64>,
    #[ts(type = "number | null")]
    pub likes_count: Option<u64>,
    pub sharing: Option<String>,
    pub release_kind: Option<PlaylistKind>,
    pub genre: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct LibraryUserItem {
    pub urn: String,
    pub id: String,
    pub username: String,
    pub avatar_raw: Option<String>,
    #[ts(type = "number | null")]
    pub followers: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct LibraryHistoryItem {
    pub id: String,
    pub track_urn: String,
    pub title: String,
    pub artist: String,
    pub artist_urn: Option<String>,
    pub artist_route: Option<String>,
    pub cover_raw: Option<String>,
    #[ts(type = "number")]
    pub duration_ms: u64,
    pub played_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct LibraryLocalItem {
    pub urn: String,
    pub title: String,
    pub artist: String,
    pub cover_raw: Option<String>,
    #[ts(type = "number")]
    pub duration_ms: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum LibraryNoticeKind {
    Syncing,
    Stalled,
    Refused,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct LibrarySyncNotice {
    pub kind: LibraryNoticeKind,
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
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct LibraryWaitRail {
    pub id: LibraryHubBlock,
    pub notice: LibrarySyncNotice,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct LibraryFreshView {
    pub items: Vec<super::releases::LibraryReleaseItem>,
    pub tracks: Vec<LibraryTrackItem>,
    #[ts(type = "number")]
    pub total: usize,
    #[ts(type = "number")]
    pub unheard: usize,
    pub loading: bool,
    pub fetching: bool,
    pub has_followings: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct LibraryStatsTeaser {
    #[ts(type = "number")]
    pub plays: u64,
    #[ts(type = "number")]
    pub listened_ms: u64,
    pub top_artist: Option<String>,
    #[ts(type = "Array<number>")]
    pub bars: Vec<u64>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct LibraryHubView {
    pub genre: Option<String>,
    pub soundprint: LibrarySoundprint,
    pub fresh: LibraryFreshView,
    pub continue_tracks: Vec<LibraryTrackItem>,
    pub stats_teaser: Option<LibraryStatsTeaser>,
    pub recap_year: Option<i32>,
    pub playlists: Vec<LibraryPlaylistItem>,
    #[ts(type = "number | null")]
    pub playlists_count: Option<u64>,
    pub liked_playlists: Vec<LibraryPlaylistItem>,
    pub liked_albums: Vec<LibraryPlaylistItem>,
    pub local_tracks: Vec<LibraryLocalItem>,
    #[ts(type = "number")]
    pub local_count: usize,
    pub artists: Vec<LibraryUserItem>,
    #[ts(type = "number | null")]
    pub artists_count: Option<u64>,
    pub superlikes: Vec<LibraryTrackItem>,
    #[ts(type = "number")]
    pub superlikes_count: u64,
    pub likes: Vec<LibraryTrackItem>,
    #[ts(type = "number | null")]
    pub likes_count: Option<u64>,
    #[ts(type = "number")]
    pub disliked_count: u64,
    pub library_empty: bool,
    pub notice: Option<LibrarySyncNotice>,
    pub waiting_rails: Vec<LibraryWaitRail>,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct LibraryCollectionView {
    pub section: LibrarySection,
    #[ts(type = "`ui_selection:${string}` | null")]
    pub selection_key: Option<String>,
    pub filter: String,
    pub genres: Vec<String>,
    pub available_genres: Vec<GenreCountItem>,
    pub loading: bool,
    pub fetching_more: bool,
    pub more: bool,
    pub sort: TrackSort,
    #[ts(type = "number | null")]
    pub total: Option<u64>,
    pub orderable: bool,
    pub online: bool,
    pub tracks: Vec<LibraryTrackItem>,
    pub created_playlists: Vec<LibraryPlaylistItem>,
    pub liked_playlists: Vec<LibraryPlaylistItem>,
    pub liked_albums: Vec<LibraryPlaylistItem>,
    pub users: Vec<LibraryUserItem>,
    pub history: Vec<LibraryHistoryItem>,
    pub stats: Option<Stats>,
    pub stats_period: StatsPeriod,
    pub stats_placeholder: bool,
    pub superlike_quota: Option<SuperlikeQuota>,
    pub notice: Option<LibrarySyncNotice>,
    pub mine_wait: Option<LibrarySyncNotice>,
    pub liked_wait: Option<LibrarySyncNotice>,
}

impl Default for LibraryCollectionView {
    fn default() -> Self {
        Self {
            section: LibrarySection::Likes,
            selection_key: Some(crate::ui_selection::selection_slice_key("library:likes")),
            filter: String::new(),
            genres: Vec::new(),
            available_genres: Vec::new(),
            loading: false,
            fetching_more: false,
            more: false,
            sort: TrackSort::Default,
            total: None,
            orderable: false,
            online: true,
            tracks: Vec::new(),
            created_playlists: Vec::new(),
            liked_playlists: Vec::new(),
            liked_albums: Vec::new(),
            users: Vec::new(),
            history: Vec::new(),
            stats: None,
            stats_period: StatsPeriod::Month,
            stats_placeholder: false,
            superlike_quota: None,
            notice: None,
            mine_wait: None,
            liked_wait: None,
        }
    }
}
