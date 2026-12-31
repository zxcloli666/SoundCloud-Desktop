use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::ui_library::LibraryOrderSection;

pub const UI_CONTEXT_MENU_KEY: &str = "ui.context_menu";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum TrackMenuSurface {
    Library,
    Collection,
    Search,
    Queue,
    Home,
    Discover,
    Offline,
    Track,
    Player,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct OpenTrackMenuArgs {
    pub urn: String,
    pub surface: TrackMenuSurface,
    pub x: f64,
    pub y: f64,
    #[serde(default)]
    pub queue_index: Option<usize>,
    #[serde(default)]
    pub selection_key: Option<String>,
    #[serde(default)]
    pub playlist_urn: Option<String>,
    #[serde(default)]
    pub order_section: Option<LibraryOrderSection>,
    #[serde(default)]
    pub above: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct OpenPlaylistMenuArgs {
    pub urn: String,
    pub x: f64,
    pub y: f64,
    #[serde(default)]
    pub above: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct OpenAlbumMenuArgs {
    pub id: String,
    pub x: f64,
    pub y: f64,
    #[serde(default)]
    #[ts(optional)]
    pub above: Option<bool>,
    #[serde(default)]
    #[ts(optional)]
    pub title: Option<String>,
    #[serde(default)]
    #[ts(optional)]
    pub artist: Option<String>,
    #[serde(default)]
    #[ts(optional)]
    pub cover_raw: Option<String>,
    #[serde(default)]
    #[ts(optional)]
    pub sc_playlist_urn: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum ArtistMenuKind {
    Artist,
    User,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct OpenArtistMenuArgs {
    pub id: String,
    pub kind: ArtistMenuKind,
    pub x: f64,
    pub y: f64,
    #[serde(default)]
    #[ts(optional)]
    pub above: Option<bool>,
    #[serde(default)]
    #[ts(optional)]
    pub name: Option<String>,
    #[serde(default)]
    #[ts(optional)]
    pub avatar_raw: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct RunMenuArgs {
    pub id: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum MenuCopyKind {
    Link,
    Label,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct MenuCopyDoneArgs {
    pub kind: MenuCopyKind,
    pub ok: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct MenuRunOutcome {
    pub navigate: Option<String>,
    pub copy_text: Option<String>,
    pub copy_kind: Option<MenuCopyKind>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum MenuIcon {
    Play,
    ListStart,
    ListEnd,
    ListX,
    ListChecks,
    Heart,
    Star,
    PlaylistAdd,
    HardDrive,
    Download,
    Image,
    ArrowUp,
    ArrowDown,
    Trash,
    Moments,
    Disc,
    User,
    Link,
    Copy,
    Dislike,
    Ban,
    Pin,
    Send,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ContextMenuHeader {
    pub title: String,
    pub subtitle: String,
    pub cover_raw: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ContextMenuItem {
    pub id: String,
    pub icon: MenuIcon,
    pub label_key: String,
    pub label_arg: Option<String>,
    pub active: bool,
    pub danger: bool,
    pub disabled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ContextMenuGroup {
    pub id: String,
    pub items: Vec<ContextMenuItem>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ContextMenuView {
    #[ts(type = "number")]
    pub id: u64,
    pub x: f64,
    pub y: f64,
    pub above: bool,
    pub header: ContextMenuHeader,
    pub groups: Vec<ContextMenuGroup>,
}
