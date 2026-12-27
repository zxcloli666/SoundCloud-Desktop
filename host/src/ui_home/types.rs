use sc_library::{ClusterId, TrackRating, WaveTrouble};
use scd_settings::HomeShelfTab;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const UI_HOME_LAYOUT_KEY: &str = "ui.home_layout";
pub const UI_HOME_WAVE_KEY: &str = "ui.home_wave";
pub const UI_HOME_UP_NEXT_KEY: &str = "ui.home_up_next";
pub const UI_HOME_SHELF_KEY: &str = "ui.home_shelf";
pub const UI_HOME_MOMENTS_KEY: &str = "ui.home_moments";
pub const UI_HOME_RELEASES_KEY: &str = "ui.home_releases";
pub const UI_HOME_ARCHIVE_KEY: &str = "ui.home_archive";
pub const UI_HOME_ACTIVITY_KEY: &str = "ui.home_activity";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum HomeBlock {
    River,
    Activity,
    Moments,
    Shelf,
    Releases,
    Superlikes,
    Likes,
    Recommended,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct HomeStationEntry {
    pub id: ClusterId,
    pub hidden: bool,
    pub locked: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct HomeLayoutView {
    pub blocks: Vec<HomeBlock>,
    pub all_stations: Vec<HomeStationEntry>,
    pub authenticated: bool,
    pub premium: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct HomeWaveRow {
    pub urn: String,
    pub artist_id: Option<String>,
    pub artist_route: Option<String>,
    pub title: String,
    pub subtitle: String,
    pub cover_raw: Option<String>,
    #[ts(type = "number")]
    pub duration_ms: u64,
    pub rating: Option<TrackRating>,
    pub has_video: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct HomeWaveView {
    pub stations: Vec<ClusterId>,
    pub active: ClusterId,
    pub rows: Vec<HomeWaveRow>,
    pub mosaic_urns: Vec<String>,
    pub can_play: bool,
    pub loading: bool,
    pub fetching: bool,
    pub trouble: Option<WaveTrouble>,
}

impl Default for HomeWaveView {
    fn default() -> Self {
        Self {
            stations: vec![ClusterId::Wave],
            active: ClusterId::Wave,
            rows: Vec::new(),
            mosaic_urns: Vec::new(),
            can_play: false,
            loading: false,
            fetching: false,
            trouble: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct HomeUpNextItem {
    pub urn: String,
    #[ts(type = "number")]
    pub queue_index: usize,
    pub title: String,
    pub artist: String,
    pub artist_route: Option<String>,
    pub cover_raw: Option<String>,
    #[ts(type = "number")]
    pub duration_ms: u64,
    pub rating: Option<TrackRating>,
    pub has_video: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct HomeUpNextView {
    pub items: Vec<HomeUpNextItem>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum HomeShelfItemKind {
    Track,
    Release,
    User,
    Playlist,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct HomeShelfItem {
    pub key: String,
    pub urn: String,
    pub kind: HomeShelfItemKind,
    pub heard: bool,
    pub title: String,
    pub subtitle: String,
    pub artist_route: Option<String>,
    pub cover_raw: Option<String>,
    pub age: Option<String>,
    pub target_id: Option<String>,
    #[ts(type = "number | null")]
    pub count: Option<u64>,
    pub rating: Option<TrackRating>,
    pub has_video: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct HomeShelfView {
    pub tab: HomeShelfTab,
    pub open: bool,
    pub loading: bool,
    pub fetching: bool,
    pub error: bool,
    pub more: bool,
    pub locked: bool,
    pub items: Vec<HomeShelfItem>,
    #[ts(type = "number")]
    pub unheard_releases: usize,
    #[ts(type = "number")]
    pub releases_count: usize,
}

impl Default for HomeShelfView {
    fn default() -> Self {
        Self {
            tab: HomeShelfTab::Liked,
            open: true,
            loading: false,
            fetching: false,
            error: false,
            more: false,
            locked: false,
            items: Vec::new(),
            unheard_releases: 0,
            releases_count: 0,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct HomeMomentsView {
    pub urns: Vec<String>,
    pub loading: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct HomeReleasesView {
    pub items: Vec<crate::ui_library::LibraryReleaseItem>,
    pub urns: Vec<String>,
    pub heard: Vec<String>,
    #[ts(type = "number")]
    pub unheard: usize,
    pub loading: bool,
    pub error: bool,
    pub locked: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct HomeArchiveShelf {
    pub urns: Vec<String>,
    pub loading: bool,
    pub error: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct HomeArchiveView {
    pub superlikes: HomeArchiveShelf,
    pub likes: HomeArchiveShelf,
    pub recommended: HomeArchiveShelf,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct HomeMountArgs {
    pub mounted: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct HomePlayStationRowArgs {
    pub station: ClusterId,
    pub urn: String,
    #[serde(default)]
    #[ts(optional)]
    pub artist_id: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum HomeShelfKind {
    Liked,
    Superliked,
    Releases,
    Artists,
    Playlists,
    History,
    Recommended,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct HomeActivityItem {
    #[serde(alias = "user_urn")]
    pub user_urn: String,
    pub username: String,
    #[serde(default, alias = "avatar_url")]
    pub avatar_url: Option<String>,
    #[serde(alias = "track_urn")]
    pub track_urn: String,
    pub title: String,
    pub artist: String,
    #[serde(default, alias = "artwork_url")]
    pub artwork_url: Option<String>,
    #[serde(default, alias = "room_host_id")]
    pub room_host_id: Option<String>,
    #[serde(default)]
    pub room_listeners: Option<u32>,
    #[serde(default)]
    pub room_max_listeners: Option<u32>,
    #[serde(default, alias = "has_star")]
    pub has_star: bool,
    #[serde(default)]
    pub tag: Option<crate::ui_tags::UserTagView>,
    #[serde(default, alias = "updated_secs_ago")]
    #[ts(type = "number")]
    pub updated_secs_ago: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct HomeActivityView {
    pub items: Vec<HomeActivityItem>,
    pub loading: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct HomePlayActivityArgs {
    pub track_urn: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct HomePlayShelfArgs {
    pub shelf: HomeShelfKind,
    #[serde(default)]
    #[ts(optional)]
    pub urn: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct HomeShelfArgs {
    pub shelf: HomeShelfKind,
}
