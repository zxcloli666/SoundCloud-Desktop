use sc_chat::{ConversationKind, Embed, Millis, UserRef};
use sc_chat_runtime::PublicLogEntry;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::ui_chat::{ChatErrorCode, ChatRowTimeView, ChatSoonTimeView};

pub const UI_CHAT_THREAD_MODALS_KEY: &str = "ui.chat_thread_modals";
pub const UI_CHAT_SHARE_KEY: &str = "ui.chat_share";
pub const UI_CHAT_PUBLIC_LOG_KEY: &str = "ui.chat_public_log";
pub const UI_CHAT_THREAD_CLOCK_KEY: &str = "ui.chat_thread_clock";
pub const UI_CHAT_ROOM_PREVIEW_FAMILY: &str = "ui_chat_room_preview:";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum ChatInfoTab {
    #[default]
    Tracks,
    Members,
    Gallery,
    Staff,
    Log,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum ChatAddMembersMode {
    #[default]
    Members,
    Moderator,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum ChatSanctionKind {
    Mute,
    Ban,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatShareTargetView {
    pub id: String,
    pub kind: ConversationKind,
    pub title: Option<String>,
    pub avatar: Option<String>,
    pub is_room: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatDeleteMsgView {
    pub conv_id: String,
    pub client_id: String,
    pub can_delete_for_all: bool,
    pub busy: bool,
    pub error: Option<ChatErrorCode>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatForwardView {
    pub from_conv_id: String,
    pub client_id: String,
    pub query: String,
    pub targets: Vec<ChatShareTargetView>,
    pub selected: Vec<String>,
    pub busy: bool,
    pub error: Option<ChatErrorCode>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatLinkConfirmView {
    pub url: String,
    pub host: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatSanctionView {
    pub conv_id: String,
    pub user_id: String,
    pub name: String,
    pub avatar: Option<String>,
    pub kind: ChatSanctionKind,
    pub seconds: Option<u32>,
    pub busy: bool,
    pub error: Option<ChatErrorCode>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatInfoView {
    pub conv_id: String,
    pub tab: ChatInfoTab,
    pub invite_busy: bool,
    pub invite_error: Option<ChatErrorCode>,
    pub ttl_options: Vec<Option<u32>>,
    pub slow_mode_options: Vec<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatAddMembersView {
    pub conv_id: String,
    pub mode: ChatAddMembersMode,
    pub limit: u32,
    pub query: String,
    pub picked: Vec<UserRef>,
    pub items: Vec<UserRef>,
    pub searching: bool,
    pub loading: bool,
    pub busy: bool,
    pub error: Option<ChatErrorCode>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatThreadModalsView {
    pub delete_msg: Option<ChatDeleteMsgView>,
    pub forward: Option<ChatForwardView>,
    pub link_confirm: Option<ChatLinkConfirmView>,
    pub sanction: Option<ChatSanctionView>,
    pub info: Option<ChatInfoView>,
    pub add_members: Option<ChatAddMembersView>,
    pub public_mute_options: Vec<u32>,
    pub quick_emojis: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatShareUiView {
    pub open: bool,
    pub session: u32,
    pub embed: Option<Embed>,
    pub query: String,
    pub targets: Vec<ChatShareTargetView>,
    pub selected: Vec<String>,
    pub busy: bool,
    pub error: Option<ChatErrorCode>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatPublicLogRowView {
    pub entry: PublicLogEntry,
    pub date: ChatRowTimeView,
    pub until: Option<ChatSoonTimeView>,
    pub can_lift: bool,
    pub busy: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatPublicLogView {
    pub open: bool,
    pub entries: Vec<ChatPublicLogRowView>,
    pub has_more: bool,
    pub loading: bool,
    pub failed: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatThreadClockView {
    pub today_key: String,
    pub yesterday_key: String,
    pub this_year: i32,
    pub public_slow_left_s: u32,
    pub public_slow_total_s: u32,
    pub public_mute_left_s: u32,
    pub public_mute_progress_milli: u16,
    pub public_mute_until: Option<ChatSoonTimeView>,
    pub public_gate_left_s: u32,
    pub public_gate_until: Option<ChatSoonTimeView>,
    pub public_newcomer_left_s: u32,
    #[ts(type = "number")]
    pub expiry_now_ms: Millis,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatRoomPreviewView {
    pub code: String,
    pub live: bool,
    pub full: bool,
    pub here: bool,
    pub loading: bool,
    pub joining: bool,
    pub title: Option<String>,
    pub host: Option<String>,
    pub host_star: bool,
    pub listeners: u32,
    pub capacity: u32,
    pub track_title: Option<String>,
    pub track_artist: Option<String>,
    pub track_art: Option<String>,
    pub cover_url: Option<String>,
}
