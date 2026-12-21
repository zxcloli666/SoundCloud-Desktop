use sc_chat::{Millis, RoomImages};
use sc_rooms::{
    RoomChatLink, RoomExit, RoomHandoff, RoomMemberActions, RoomMemberRole, RoomSeatsState,
};
use sc_settings::RoomCrossfade;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const UI_CHAT_ROOM_SHELL_KEY: &str = "ui.chat_room_shell";
pub const UI_CHAT_ROOM_HEADER_KEY: &str = "ui.chat_room_header";
pub const UI_CHAT_ROOM_SLEEVE_KEY: &str = "ui.chat_room_sleeve";
pub const UI_CHAT_ROOM_MEMBERS_KEY: &str = "ui.chat_room_members";
pub const UI_CHAT_ROOM_RULES_KEY: &str = "ui.chat_room_rules";
pub const UI_CHAT_ROOM_COVER_KEY: &str = "ui.chat_room_cover";
pub const UI_CHAT_ROOM_SUGGEST_KEY: &str = "ui.chat_room_suggest";

pub const STAR_CAPACITY: u32 = 25;
pub const STAR_MODERATORS: u32 = 8;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum RoomStarState {
    Star,
    #[default]
    Free,
    Soon,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatRoomMutedView {
    pub until: Millis,
    pub left_s: u32,
    pub share_milli: u16,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatRoomShellView {
    pub active: bool,
    pub exit: Option<RoomExit>,
    pub exit_code: Option<String>,
    pub conv_id: Option<String>,
    pub link: RoomChatLink,
    pub purged: bool,
    pub show_thread: bool,
    pub is_host: bool,
    pub is_moderator: bool,
    pub moderation: bool,
    pub can_suggest: bool,
    pub handoff: Option<RoomHandoff>,
    pub muted: Option<ChatRoomMutedView>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatRoomHeaderView {
    pub code: String,
    pub invite_text: String,
    pub title: Option<String>,
    pub host_name: String,
    pub title_editable: bool,
    pub is_host: bool,
    pub public: Option<bool>,
    pub public_busy: bool,
    pub moderation: bool,
    pub ends_on_leave: bool,
    pub next_host_name: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatRoomSleeveView {
    pub cover_raw: Option<String>,
    pub accent_index: Option<u8>,
    pub blur: u8,
    pub bloom: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatRoomMemberPuckView {
    pub user_id: String,
    pub name: String,
    pub avatar_url: Option<String>,
    pub online: bool,
    pub role: RoomMemberRole,
    pub muted: bool,
    pub is_self: bool,
    pub star: bool,
    pub actions: Option<RoomMemberActions>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatRoomMembersView {
    pub items: Vec<ChatRoomMemberPuckView>,
    pub member_count: u32,
    pub capacity: u32,
    pub star_capacity: u32,
    pub seats_state: RoomSeatsState,
    pub star_host: bool,
    pub star_state: RoomStarState,
    pub has_trial: bool,
    pub moderators_count: u32,
    pub mods_max: u32,
    pub star_mods_max: u32,
    pub moderation: bool,
    pub is_host: bool,
}

impl Default for ChatRoomMembersView {
    fn default() -> Self {
        Self {
            items: Vec::new(),
            member_count: 0,
            capacity: 10,
            star_capacity: STAR_CAPACITY,
            seats_state: RoomSeatsState::Open,
            star_host: false,
            star_state: RoomStarState::Free,
            has_trial: false,
            moderators_count: 0,
            mods_max: 2,
            star_mods_max: STAR_MODERATORS,
            moderation: false,
            is_host: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatRoomRulesView {
    pub chat_enabled: bool,
    pub links: bool,
    pub slow_mode_s: u32,
    pub slow_options: Vec<u32>,
    pub room_images: RoomImages,
    pub image_options: Vec<RoomImages>,
    pub images_busy: bool,
    pub star_host: bool,
    pub star_state: RoomStarState,
    pub has_trial: bool,
    pub is_host: bool,
    pub crossfade: RoomCrossfade,
    pub backdrop_preset: Option<String>,
    pub backdrop_has_image: bool,
    pub backdrop_hidden: bool,
    pub backdrop_can_report: bool,
    pub backdrop_conv_id: Option<String>,
}

impl Default for ChatRoomRulesView {
    fn default() -> Self {
        Self {
            chat_enabled: true,
            links: true,
            slow_mode_s: 0,
            slow_options: vec![0, 5, 15, 30],
            room_images: RoomImages::Members,
            image_options: vec![RoomImages::Members, RoomImages::Mods, RoomImages::Off],
            images_busy: false,
            star_host: false,
            star_state: RoomStarState::Free,
            has_trial: false,
            is_host: false,
            crossfade: RoomCrossfade::Room,
            backdrop_preset: None,
            backdrop_has_image: false,
            backdrop_hidden: false,
            backdrop_can_report: false,
            backdrop_conv_id: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum RoomArtworkKind {
    Avatar,
    Playlist,
    Track,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct RoomArtworkChoiceView {
    pub url: String,
    pub kind: RoomArtworkKind,
    pub label: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum RoomCoverSaving {
    Set,
    Reset,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatRoomCoverView {
    pub open: bool,
    pub loading: bool,
    pub failed: bool,
    pub partial: bool,
    pub choices: Vec<RoomArtworkChoiceView>,
    pub current_url: Option<String>,
    pub current_accent: u8,
    pub track_cover_raw: Option<String>,
    pub saving: Option<RoomCoverSaving>,
    pub error_code: Option<String>,
    pub error_attempt: u32,
    pub wait_s: u32,
    pub star_state: RoomStarState,
    pub has_trial: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct RoomSuggestTrackView {
    pub urn: String,
    pub title: String,
    pub artist: String,
    pub cover_raw: Option<String>,
    pub has_video: bool,
    pub explicit: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatRoomSuggestView {
    pub open: bool,
    pub query: String,
    pub searching: bool,
    pub results: Vec<RoomSuggestTrackView>,
    pub wait_s: u32,
    pub queuing_urns: Vec<String>,
    pub queued_urns: Vec<String>,
    pub playing_urn: Option<String>,
    pub is_host: bool,
    pub is_moderator: bool,
}
