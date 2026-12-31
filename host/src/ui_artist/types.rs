use sc_library::{ArtistRole, AuraPalette, TracksSort};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::ui_collection::CollectionTrackItem;
use crate::ui_track::TrackSimilarClusterView;
use crate::ui_track::rich_text::RichTextPart;

pub const UI_ARTIST_HERO_KEY: &str = "ui.artist_hero";
pub const UI_ARTIST_PLAY_KEY: &str = "ui.artist_play";
pub const UI_ARTIST_WAVE_KEY: &str = "ui.artist_wave";
pub const UI_ARTIST_TABS_KEY: &str = "ui.artist_tabs";
pub const UI_ARTIST_TRACKS_KEY: &str = "ui.artist_tracks";
pub const UI_ARTIST_SNIPPETS_KEY: &str = "ui.artist_snippets";
pub const UI_ARTIST_COVERS_KEY: &str = "ui.artist_covers";
pub const UI_ARTIST_ALBUMS_KEY: &str = "ui.artist_albums";
pub const UI_ARTIST_RELATED_KEY: &str = "ui.artist_related";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum ArtistTabId {
    #[default]
    Tracks,
    Appears,
    Snippets,
    Covers,
    Albums,
    Related,
    About,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum ArtistTracksViewMode {
    #[default]
    List,
    Years,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ArtistSocialItem {
    pub kind: String,
    pub label: String,
    pub url: String,
    pub source: String,
    pub verified: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ArtistScAccountItem {
    pub sc_user_id: String,
    pub urn: String,
    pub role: String,
    pub verified: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ArtistHeroView {
    pub id: String,
    pub loaded: bool,
    pub loading: bool,
    pub fetching: bool,
    pub error: Option<String>,
    pub not_found: bool,
    pub name: String,
    pub country: Option<String>,
    pub bio: Option<String>,
    pub bio_parts: Vec<RichTextPart>,
    pub avatar_raw: Option<String>,
    pub verified: bool,
    pub confidence: f64,
    pub has_star: bool,
    pub aura: Option<AuraPalette>,
    pub glow: Vec<String>,
    pub is_pinned: bool,
    pub is_blocked: bool,
    pub primary_sc_user_urn: Option<String>,
    pub is_followed: bool,
    pub track_count_primary: u32,
    pub track_count_featured: u32,
    pub snippet_count: u32,
    pub album_count: u32,
    pub related_count: usize,
    pub covers_count: usize,
    pub socials: Vec<ArtistSocialItem>,
    pub sc_accounts: Vec<ArtistScAccountItem>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ArtistPlayView {
    pub playing_all: bool,
    pub paused_all: bool,
    pub can_play_all: bool,
    pub wave_playing: bool,
    pub wave_paused: bool,
    pub can_play_wave: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ArtistWaveView {
    pub artist_id: String,
    pub artist_name: String,
    pub collapsed: bool,
    pub loading: bool,
    pub clusters: Vec<TrackSimilarClusterView>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ArtistTabItem {
    pub id: ArtistTabId,
    pub count: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ArtistTabsView {
    pub active: ArtistTabId,
    pub tabs: Vec<ArtistTabItem>,
    pub sort: TracksSort,
    pub view: ArtistTracksViewMode,
}

impl Default for ArtistTabsView {
    fn default() -> Self {
        Self {
            active: ArtistTabId::Tracks,
            tabs: Vec::new(),
            sort: TracksSort::Popular,
            view: ArtistTracksViewMode::List,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ArtistYearTracksGroup {
    pub year: Option<u32>,
    #[ts(type = "number")]
    pub duration_ms: u64,
    pub items: Vec<CollectionTrackItem>,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ArtistTracksView {
    pub id: String,
    #[ts(type = "`ui_selection:${string}` | null")]
    pub selection_key: Option<String>,
    pub role: ArtistRole,
    pub view: ArtistTracksViewMode,
    pub loading: bool,
    pub error: Option<String>,
    pub available: Vec<CollectionTrackItem>,
    pub wanted: Vec<CollectionTrackItem>,
    pub year_buckets: Vec<ArtistYearTracksGroup>,
    pub total_count: usize,
    #[ts(type = "number")]
    pub total_duration_ms: u64,
    pub tagged_years: usize,
}

impl Default for ArtistTracksView {
    fn default() -> Self {
        Self {
            id: String::new(),
            selection_key: None,
            role: ArtistRole::Primary,
            view: ArtistTracksViewMode::List,
            loading: false,
            error: None,
            available: Vec::new(),
            wanted: Vec::new(),
            year_buckets: Vec::new(),
            total_count: 0,
            total_duration_ms: 0,
            tagged_years: 0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ArtistSnippetsView {
    pub id: String,
    #[ts(type = "`ui_selection:${string}` | null")]
    pub selection_key: Option<String>,
    pub sort: TracksSort,
    pub loading: bool,
    pub fetching_more: bool,
    pub more: bool,
    pub error: Option<String>,
    pub tracks: Vec<CollectionTrackItem>,
    pub total_count: usize,
    #[ts(type = "number")]
    pub total_duration_ms: u64,
}

impl Default for ArtistSnippetsView {
    fn default() -> Self {
        Self {
            id: String::new(),
            selection_key: None,
            sort: TracksSort::Popular,
            loading: false,
            fetching_more: false,
            more: false,
            error: None,
            tracks: Vec::new(),
            total_count: 0,
            total_duration_ms: 0,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ArtistCoversView {
    pub id: String,
    #[ts(type = "`ui_selection:${string}` | null")]
    pub selection_key: Option<String>,
    pub loading: bool,
    pub error: Option<String>,
    pub tracks: Vec<CollectionTrackItem>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ArtistAlbumCardItem {
    pub id: String,
    pub album_id: Option<String>,
    pub sc_playlist_urn: Option<String>,
    pub route: String,
    pub title: String,
    pub kind: String,
    pub release_year: Option<u32>,
    pub cover_raw: Option<String>,
    pub role: String,
    pub available_track_count: Option<u32>,
    pub total_track_count: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ArtistYearAlbumsGroup {
    pub year: Option<u32>,
    pub items: Vec<ArtistAlbumCardItem>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ArtistAlbumsView {
    pub id: String,
    pub loading: bool,
    pub error: Option<String>,
    pub total: usize,
    pub buckets: Vec<ArtistYearAlbumsGroup>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ArtistRelatedItem {
    pub id: String,
    pub name: String,
    pub country: Option<String>,
    pub avatar_raw: Option<String>,
    pub affinity_pct: u32,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ArtistRelatedView {
    pub id: String,
    pub items: Vec<ArtistRelatedItem>,
}
