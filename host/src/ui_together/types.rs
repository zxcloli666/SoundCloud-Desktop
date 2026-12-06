use sc_chat::RoomImages;
use sc_rooms::{
    RoomError, RoomMemberActions, RoomMemberRole, RoomPlaybackStatus, RoomSeatsState,
    RoomSyncBadgeKind, RoomSyncTone,
};
use sc_settings::{RoomAccess, RoomCrossfade};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const UI_TOGETHER_SHELL_KEY: &str = "ui.together_shell";
pub const UI_TOGETHER_LIVE_KEY: &str = "ui.together_live";
pub const UI_TOGETHER_TRACK_KEY: &str = "ui.together_track";
pub const UI_TOGETHER_MEMBERS_KEY: &str = "ui.together_members";
pub const UI_TOGETHER_SYNC_KEY: &str = "ui.together_sync";
pub const UI_TOGETHER_OPEN_KEY: &str = "ui.together_open";
pub const UI_TOGETHER_BACKDROP_KEY: &str = "ui.together_backdrop";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum TogetherView {
    #[default]
    Start,
    OpenRooms,
    Live,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TogetherShellView {
    pub open: bool,
    pub view: TogetherView,
    pub in_room: bool,
    pub connecting: bool,
    pub reconnecting: bool,
    pub online_count: u32,
    pub docked: bool,
    pub error: Option<RoomError>,
    pub access: RoomAccess,
    pub open_available: bool,
    pub open_count: u32,
}

impl Default for TogetherShellView {
    fn default() -> Self {
        Self {
            open: false,
            view: TogetherView::Start,
            in_room: false,
            connecting: false,
            reconnecting: false,
            online_count: 0,
            docked: false,
            error: None,
            access: RoomAccess::Private,
            open_available: true,
            open_count: 0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TogetherLiveView {
    pub active: bool,
    pub code: String,
    pub title: Option<String>,
    pub is_host: bool,
    pub public: bool,
    pub ends_on_leave: bool,
    pub next_host_name: Option<String>,
    pub invite_text: String,
    pub crossfade: RoomCrossfade,
    pub moderation_enabled: bool,
    pub chat_enabled: bool,
    pub links: bool,
    pub slow_mode_s: u32,
    pub room_images: RoomImages,
    pub star_host: bool,
    pub capacity: u32,
    pub mods_max: u32,
    pub cover_raw: Option<String>,
    pub cover_accent: Option<u8>,
    pub backdrop_preset: Option<String>,
    pub backdrop_image_src: Option<String>,
    pub backdrop_has_image: bool,
    pub backdrop_hidden: bool,
}

impl Default for TogetherLiveView {
    fn default() -> Self {
        Self {
            active: false,
            code: String::new(),
            title: None,
            is_host: false,
            public: false,
            ends_on_leave: false,
            next_host_name: None,
            invite_text: String::new(),
            crossfade: RoomCrossfade::Room,
            moderation_enabled: false,
            chat_enabled: true,
            links: true,
            slow_mode_s: 0,
            room_images: RoomImages::Members,
            star_host: false,
            capacity: 10,
            mods_max: 2,
            cover_raw: None,
            cover_accent: None,
            backdrop_preset: None,
            backdrop_image_src: None,
            backdrop_has_image: false,
            backdrop_hidden: false,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TogetherTrackView {
    pub host_name: String,
    pub is_host: bool,
    pub status: RoomPlaybackStatus,
    pub urn: Option<String>,
    pub title: Option<String>,
    pub artist: Option<String>,
    pub cover_raw: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TogetherMemberItem {
    pub user_id: String,
    pub name: String,
    pub avatar_url: Option<String>,
    pub online: bool,
    pub ready: bool,
    pub show_ready: bool,
    pub role: RoomMemberRole,
    pub is_self: bool,
    pub muted: bool,
    pub actions: Option<RoomMemberActions>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TogetherMembersView {
    pub total: u32,
    pub online_count: u32,
    pub capacity: u32,
    pub seats_state: RoomSeatsState,
    pub moderation_enabled: bool,
    pub star_host: bool,
    pub items: Vec<TogetherMemberItem>,
}

impl Default for TogetherMembersView {
    fn default() -> Self {
        Self {
            total: 0,
            online_count: 0,
            capacity: 10,
            seats_state: RoomSeatsState::Open,
            moderation_enabled: false,
            star_host: false,
            items: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TogetherSyncView {
    pub visible: bool,
    pub tone: RoomSyncTone,
    pub kind: RoomSyncBadgeKind,
    pub count: u32,
    #[ts(type = "number")]
    pub drift_ms: i64,
    pub nudging: bool,
    pub drift_text: Option<String>,
}

impl Default for TogetherSyncView {
    fn default() -> Self {
        Self {
            visible: false,
            tone: RoomSyncTone::Good,
            kind: RoomSyncBadgeKind::Synced,
            count: 0,
            drift_ms: 0,
            nudging: false,
            drift_text: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TogetherOpenRoomItem {
    pub host_id: String,
    pub title: Option<String>,
    pub host_name: String,
    pub host_avatar_url: Option<String>,
    pub track_line: Option<String>,
    pub cover_raw: Option<String>,
    pub cover_accent: Option<u8>,
    pub backdrop_preset: Option<String>,
    pub listeners: u32,
    pub capacity: u32,
    pub full: bool,
    pub seat_ratio: u32,
    pub star_host: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TogetherOpenView {
    pub available: bool,
    pub loaded: bool,
    pub loading: bool,
    pub failed: bool,
    pub error: Option<RoomError>,
    pub query: String,
    pub hide_full: bool,
    pub total_count: u32,
    pub rooms: Vec<TogetherOpenRoomItem>,
}

impl Default for TogetherOpenView {
    fn default() -> Self {
        Self {
            available: true,
            loaded: false,
            loading: false,
            failed: false,
            error: None,
            query: String::new(),
            hide_full: false,
            total_count: 0,
            rooms: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum TogetherBackdropKind {
    #[default]
    None,
    Preset,
    Image,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum TogetherBackdropLock {
    Star,
    Role,
    Connecting,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TogetherBackdropView {
    pub open: bool,
    pub report_open: bool,
    pub active_kind: TogetherBackdropKind,
    pub preset_id: Option<String>,
    pub media_id: Option<String>,
    pub image_src: Option<String>,
    pub hidden: bool,
    pub preparing: bool,
    pub uploading: bool,
    pub conversation_id: Option<String>,
    pub star_host: bool,
    pub can_edit: bool,
    pub can_report: bool,
    pub lock: Option<TogetherBackdropLock>,
    #[ts(type = "number | null")]
    pub cooldown_until: Option<i64>,
    pub cover_raw: Option<String>,
    pub cover_accent: Option<u8>,
    pub room_title: String,
    pub member_count: u32,
    pub error: Option<RoomError>,
}
