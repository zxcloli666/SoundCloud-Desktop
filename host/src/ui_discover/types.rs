use sc_library::TrackRating;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub use super::types_catalog::{
    DiscoverAlbumCard, DiscoverAlbumFeedView, DiscoverAlbumKindFilter, DiscoverAlbumMode,
    DiscoverAlbumShelf, DiscoverArtistCard, DiscoverCatalogView, DiscoverTab, DiscoverYearBucket,
    UI_DISCOVER_CATALOG_KEY,
};
pub use super::types_charts::{DiscoverChartItemView, DiscoverChartsView, UI_DISCOVER_CHARTS_KEY};

pub const UI_DISCOVER_ATLAS_KEY: &str = "ui.discover_atlas";
pub const UI_DISCOVER_TERRITORY_KEY: &str = "ui.discover_territory";
pub const UI_DISCOVER_FEATURED_KEY: &str = "ui.discover_featured";
pub const UI_DISCOVER_STATIONS_KEY: &str = "ui.discover_stations";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum DiscoverEnergyBand {
    Calm,
    #[default]
    Mid,
    Drive,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct DiscoverAtlasNode {
    pub key: String,
    pub label: String,
    pub query: String,
    pub color: String,
    pub energy: f64,
    pub energy_band: DiscoverEnergyBand,
    pub in_taste: bool,
    #[ts(type = "number | null")]
    pub share_pct: Option<u32>,
    pub x: f32,
    pub y: f32,
    #[ts(type = "number")]
    pub size_px: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct DiscoverAtlasView {
    #[ts(type = "number | null")]
    pub artists_count: Option<u64>,
    #[ts(type = "number | null")]
    pub albums_count: Option<u64>,
    #[ts(type = "number | null")]
    pub fresh_count: Option<u64>,
    pub summary_loading: bool,
    pub surprising: bool,
    pub logged_in: bool,
    pub can_play_wave: bool,
    pub loading: bool,
    pub error: bool,
    pub active_genre: Option<String>,
    pub active_color: String,
    pub active_x: f32,
    pub active_y: f32,
    pub compact: bool,
    pub nodes: Vec<DiscoverAtlasNode>,
}

impl Default for DiscoverAtlasView {
    fn default() -> Self {
        Self {
            artists_count: None,
            albums_count: None,
            fresh_count: None,
            summary_loading: false,
            surprising: false,
            logged_in: true,
            can_play_wave: false,
            loading: false,
            error: false,
            active_genre: None,
            active_color: "#5eead4".into(),
            active_x: 50.0,
            active_y: 40.0,
            compact: false,
            nodes: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct DiscoverTerritoryTrack {
    pub urn: String,
    pub title: String,
    pub artist: String,
    pub artist_urn: Option<String>,
    pub artist_route: Option<String>,
    pub cover_raw: Option<String>,
    #[ts(type = "number")]
    pub duration_ms: u64,
    pub rating: Option<TrackRating>,
    pub has_video: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct DiscoverTerritoryView {
    pub genre_key: String,
    pub label: String,
    pub color: String,
    pub energy: f64,
    pub energy_band: DiscoverEnergyBand,
    pub in_taste: bool,
    pub loading: bool,
    pub error: bool,
    pub can_play: bool,
    pub items: Vec<DiscoverTerritoryTrack>,
}

impl Default for DiscoverTerritoryView {
    fn default() -> Self {
        Self {
            genre_key: String::new(),
            label: String::new(),
            color: "#5eead4".into(),
            energy: 0.5,
            energy_band: DiscoverEnergyBand::Mid,
            in_taste: false,
            loading: false,
            error: false,
            can_play: false,
            items: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum DiscoverFeaturedItem {
    Track {
        urn: String,
        title: String,
        artist: String,
        artist_urn: Option<String>,
        artist_route: Option<String>,
        cover_raw: Option<String>,
        genre: Option<String>,
        #[ts(type = "number")]
        plays: u64,
        rating: Option<TrackRating>,
        has_video: bool,
    },
    Playlist {
        urn: String,
        title: String,
        author: Option<String>,
        author_urn: Option<String>,
        cover_raw: Option<String>,
        #[ts(type = "number")]
        track_count: u64,
        #[ts(type = "number")]
        likes: u64,
        track_urns: Vec<String>,
    },
    User {
        urn: String,
        username: String,
        avatar_raw: Option<String>,
        #[ts(type = "number | null")]
        followers: Option<u64>,
    },
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct DiscoverFeaturedView {
    pub loading: bool,
    pub item: Option<DiscoverFeaturedItem>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum DiscoverStationTab {
    #[default]
    FreshDrops,
    SameVibe,
    DeepCuts,
    CloseWorlds,
    Spotlight,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct DiscoverStationTrack {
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

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum DiscoverSpotlightItem {
    Album { album: DiscoverAlbumCard },
    Artist { artist: DiscoverArtistCard },
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct DiscoverStationsView {
    pub loading: bool,
    pub error: bool,
    pub tabs: Vec<DiscoverStationTab>,
    pub active_tab: DiscoverStationTab,
    pub tracks: Vec<DiscoverStationTrack>,
    pub spotlight: Vec<DiscoverSpotlightItem>,
}
