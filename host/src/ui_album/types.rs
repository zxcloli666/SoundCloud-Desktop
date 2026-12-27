use sc_library::AuraPalette;
use serde::Serialize;
use ts_rs::TS;

use crate::ui_collection::CollectionTrackItem;

pub const UI_ALBUM_HERO_KEY: &str = "ui.album_hero";
pub const UI_ALBUM_LIKE_KEY: &str = "ui.album_like";
pub const UI_ALBUM_PLAY_KEY: &str = "ui.album_play";
pub const UI_ALBUM_CAST_KEY: &str = "ui.album_cast";
pub const UI_ALBUM_TRACKS_KEY: &str = "ui.album_tracks";
pub const UI_ALBUM_SAVE_KEY: &str = "ui.album_save";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct AlbumArtistItem {
    pub id: String,
    pub name: String,
    pub role: String,
    pub avatar_raw: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct AlbumHeroView {
    pub id: String,
    pub loaded: bool,
    pub loading: bool,
    pub fetching: bool,
    pub error: Option<String>,
    pub offline_copy: bool,
    pub title: String,
    pub kind: String,
    pub cover_raw: Option<String>,
    pub verified: bool,
    pub release_year: Option<u32>,
    #[ts(type = "number")]
    pub track_count: usize,
    #[ts(type = "number")]
    pub available_count: usize,
    #[ts(type = "number")]
    pub total_duration_ms: u64,
    pub primary_artist: Option<AlbumArtistItem>,
    pub featured_artists: Vec<AlbumArtistItem>,
    pub has_star: bool,
    pub aura: Option<AuraPalette>,
    pub sc_playlist_urn: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct AlbumCastGroup {
    pub role: String,
    pub items: Vec<AlbumArtistItem>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct AlbumCastView {
    #[ts(type = "number")]
    pub total: usize,
    pub groups: Vec<AlbumCastGroup>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct AlbumTrackEntry {
    pub item: CollectionTrackItem,
    pub position: u32,
    #[ts(type = "number | null")]
    pub play_index: Option<usize>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct AlbumTracksView {
    pub id: String,
    #[ts(type = "`ui_selection:${string}` | null")]
    pub selection_key: Option<String>,
    pub available: Vec<CollectionTrackItem>,
    pub wanted: Vec<CollectionTrackItem>,
    pub ordered: Vec<AlbumTrackEntry>,
    #[ts(type = "number")]
    pub total_duration_ms: u64,
}
