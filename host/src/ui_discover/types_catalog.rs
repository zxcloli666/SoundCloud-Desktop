use sc_library::{AlbumKind, AlbumSort, ArtistSort, CatalogTag};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const UI_DISCOVER_CATALOG_KEY: &str = "ui.discover_catalog";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum DiscoverTab {
    #[default]
    Albums,
    Artists,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum DiscoverAlbumMode {
    #[default]
    Feed,
    Catalog,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum DiscoverAlbumKindFilter {
    #[default]
    All,
    Album,
    Ep,
    Single,
    Compilation,
}

impl DiscoverAlbumKindFilter {
    pub fn as_kind(self) -> Option<AlbumKind> {
        match self {
            Self::All => None,
            Self::Album => Some(AlbumKind::Album),
            Self::Ep => Some(AlbumKind::Ep),
            Self::Single => Some(AlbumKind::Single),
            Self::Compilation => Some(AlbumKind::Compilation),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct DiscoverAlbumCard {
    pub id: String,
    pub title: String,
    pub kind: AlbumKind,
    pub release_year: Option<i32>,
    pub release_date: Option<String>,
    pub cover_raw: Option<String>,
    pub artist_id: String,
    pub artist_name: String,
    #[ts(type = "number")]
    pub track_count: u32,
    #[ts(type = "number")]
    pub total_duration_ms: u64,
    pub star: bool,
    pub reason: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct DiscoverArtistCard {
    pub id: String,
    pub name: String,
    pub country: Option<String>,
    pub avatar_raw: Option<String>,
    pub verified: bool,
    pub confidence: f64,
    #[ts(type = "number")]
    pub tracks_primary: u32,
    #[ts(type = "number")]
    pub tracks_featured: u32,
    #[ts(type = "number")]
    pub albums_count: u32,
    #[ts(type = "number")]
    pub monthly_listeners: u64,
    #[ts(type = "number")]
    pub trend_pct: u32,
    pub tags: Vec<String>,
    pub star: bool,
    pub aura_orbs: Option<[String; 3]>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct DiscoverAlbumShelf {
    pub items: Vec<DiscoverAlbumCard>,
    #[ts(type = "number | null")]
    pub window_days: Option<u32>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct DiscoverAlbumFeedView {
    pub personalized: bool,
    pub today: DiscoverAlbumShelf,
    pub week: DiscoverAlbumShelf,
    pub for_you: DiscoverAlbumShelf,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct DiscoverYearBucket {
    pub year: i32,
    pub items: Vec<DiscoverAlbumCard>,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct DiscoverCatalogView {
    pub tab: DiscoverTab,
    pub query: String,
    pub album_mode: DiscoverAlbumMode,
    pub album_kind: DiscoverAlbumKindFilter,
    pub album_sort: AlbumSort,
    pub artist_sort: ArtistSort,
    pub artist_tag: String,
    pub tags: Vec<CatalogTag>,
    pub loading: bool,
    pub fetching_more: bool,
    pub error: bool,
    pub has_more: bool,
    pub capped: bool,
    pub use_year_buckets: bool,
    pub feed: DiscoverAlbumFeedView,
    pub year_buckets: Vec<DiscoverYearBucket>,
    pub albums: Vec<DiscoverAlbumCard>,
    pub artists: Vec<DiscoverArtistCard>,
}

impl Default for DiscoverCatalogView {
    fn default() -> Self {
        Self {
            tab: DiscoverTab::Albums,
            query: String::new(),
            album_mode: DiscoverAlbumMode::Feed,
            album_kind: DiscoverAlbumKindFilter::All,
            album_sort: AlbumSort::Recent,
            artist_sort: ArtistSort::Popular,
            artist_tag: "all".into(),
            tags: Vec::new(),
            loading: false,
            fetching_more: false,
            error: false,
            has_more: false,
            capped: false,
            use_year_buckets: false,
            feed: DiscoverAlbumFeedView::default(),
            year_buckets: Vec::new(),
            albums: Vec::new(),
            artists: Vec::new(),
        }
    }
}
