use sc_library::AuraPalette;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::ui_collection::CollectionTrackItem;
use crate::ui_library::{
    LibraryPlaylistItem, LibrarySoundprint, LibrarySyncNotice, LibraryUserItem,
};
use crate::ui_track::rich_text::RichTextPart;

pub const UI_USER_HERO_KEY: &str = "ui.user_hero";
pub const UI_USER_FOLLOW_KEY: &str = "ui.user_follow";
pub const UI_USER_PLAY_KEY: &str = "ui.user_play";
pub const UI_USER_MY_MUSIC_KEY: &str = "ui.user_my_music";
pub const UI_USER_TABS_KEY: &str = "ui.user_tabs";
pub const UI_USER_TRACKS_KEY: &str = "ui.user_tracks";
pub const UI_USER_PLAYLISTS_KEY: &str = "ui.user_playlists";
pub const UI_USER_CONNECTIONS_KEY: &str = "ui.user_connections";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum UserTabId {
    #[default]
    Popular,
    Tracks,
    Playlists,
    Likes,
    Followers,
    Following,
}

impl UserTabId {
    pub fn searchable(self) -> bool {
        matches!(self, Self::Popular | Self::Tracks | Self::Playlists)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum UserErrorKind {
    NotFound,
    Private,
    SignedOut,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct UserWebProfileItem {
    pub id: String,
    pub service: String,
    pub title: String,
    pub url: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct UserHeroView {
    pub urn: String,
    pub loaded: bool,
    pub loading: bool,
    pub fetching: bool,
    pub error: Option<String>,
    pub error_kind: Option<UserErrorKind>,
    pub username: String,
    pub full_name: Option<String>,
    pub description: Option<String>,
    pub description_parts: Vec<RichTextPart>,
    pub avatar_raw: Option<String>,
    pub banner_raw: Option<String>,
    pub permalink_url: Option<String>,
    pub verified: bool,
    pub plan: Option<String>,
    pub created_at: Option<String>,
    pub location: Option<String>,
    pub is_own_profile: bool,
    pub logged_in: bool,
    pub has_star: bool,
    pub star_tier: u8,
    pub aura: Option<AuraPalette>,
    pub glow: Vec<String>,
    pub custom_hex: String,
    pub aura_presets: Vec<AuraPalette>,
    pub is_pinned: bool,
    pub is_blocked: bool,
    pub followings_count: Option<u32>,
    pub track_count: Option<u32>,
    pub likes_count: Option<u32>,
    pub web_profiles: Vec<UserWebProfileItem>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct UserFollowView {
    pub urn: String,
    pub following: bool,
    pub busy: bool,
    pub followers_count: Option<u32>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct UserMyMusicView {
    pub visible: bool,
    pub soundprint: LibrarySoundprint,
    pub selected_genre: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct UserTabItem {
    pub id: UserTabId,
    pub count: Option<u32>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct UserTabsView {
    pub active: UserTabId,
    pub tabs: Vec<UserTabItem>,
    pub query: String,
    pub searchable: bool,
    pub searching: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct UserTracksView {
    pub urn: String,
    #[ts(type = "`ui_selection:${string}` | null")]
    pub selection_key: Option<String>,
    pub tab: UserTabId,
    pub searching: bool,
    pub loading: bool,
    pub loading_more: bool,
    pub more: bool,
    pub error: Option<String>,
    pub private_blocked: bool,
    pub notice: Option<LibrarySyncNotice>,
    pub tracks: Vec<CollectionTrackItem>,
    #[ts(type = "number")]
    pub total_duration_ms: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct UserPlaylistsView {
    pub urn: String,
    pub searching: bool,
    pub loading: bool,
    pub loading_more: bool,
    pub more: bool,
    pub error: Option<String>,
    pub private_blocked: bool,
    pub notice: Option<LibrarySyncNotice>,
    pub items: Vec<LibraryPlaylistItem>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum UserConnectionsMode {
    #[default]
    Followers,
    Following,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct UserConnectionsView {
    pub urn: String,
    pub mode: UserConnectionsMode,
    pub loading: bool,
    pub loading_more: bool,
    pub more: bool,
    #[ts(type = "number | null")]
    pub total: Option<u64>,
    pub error: Option<String>,
    pub private_blocked: bool,
    pub notice: Option<LibrarySyncNotice>,
    pub users: Vec<LibraryUserItem>,
}
