use sc_chat::{ChatError, ConversationKind, Millis, MineOrder};
use sc_chat_app::ChatStored;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const UI_CHAT_STORAGE_METER_KEY: &str = "ui.chat_storage_meter";
pub const UI_CHAT_STORAGE_SUMMARY_KEY: &str = "ui.chat_storage_summary";
pub const UI_CHAT_STORAGE_ITEMS_KEY: &str = "ui.chat_storage_items";
pub const UI_CHAT_STORAGE_PICK_FAMILY: &str = "ui_chat_storage_pick:";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum ChatRingTone {
    #[default]
    Mint,
    Warm,
    Bad,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum ChatStorageMode {
    #[default]
    Loading,
    Error,
    Locked,
    Full,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum ChatStorageErrorCode {
    ReadLimited,
    RequestLimit,
    Offline,
    Invalid,
    QuotaExceeded,
    Generic,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatStorageThumbView {
    pub id: String,
    pub thumb: String,
    pub placeholder: Option<String>,
    pub lost: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatStorageDeleteConfirmView {
    pub ids: Vec<String>,
    pub thumbs: Vec<ChatStorageThumbView>,
    pub count: u32,
    #[ts(type = "number")]
    pub bytes: u64,
    pub chat_reach: u32,
    pub chat_reach_plus: bool,
    pub busy: bool,
    pub error: Option<ChatStorageErrorCode>,
    pub cooldown_left_s: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatStorageDeleteAllView {
    pub files: u32,
    #[ts(type = "number")]
    pub bytes: u64,
    pub restore_window_s: u32,
    pub busy: bool,
    pub error: Option<ChatStorageErrorCode>,
    pub cooldown_left_s: u32,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatStorageMeterView {
    pub enabled: bool,
    pub star: bool,
    #[ts(type = "number")]
    pub used: u64,
    #[ts(type = "number")]
    pub quota: u64,
    #[ts(type = "number")]
    pub free: u64,
    pub share_milli: u16,
    pub pct: u8,
    pub ring_tone: ChatRingTone,
    pub ring_heat: u8,
    pub full: bool,
    pub files: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatStorageConvRowView {
    pub id: String,
    pub title: Option<String>,
    pub kind: ConversationKind,
    pub avatar: Option<String>,
    #[ts(type = "number")]
    pub bytes: u64,
    pub files: u32,
    pub gone: bool,
    pub share_milli: u16,
    pub active: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatStorageOriginView {
    pub id: String,
    pub title: Option<String>,
    pub kind: ConversationKind,
    pub avatar: Option<String>,
    pub gone: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatStorageUndoView {
    #[ts(type = "number")]
    pub key: u64,
    pub count: u32,
    #[ts(type = "number")]
    pub freed: u64,
    #[ts(type = "number")]
    pub total_ms: u64,
    #[ts(type = "number")]
    pub left_ms: u64,
    pub left_s: u32,
    pub restoring: bool,
    pub error: Option<ChatStorageErrorCode>,
    #[ts(type = "number | null")]
    pub quota_used: Option<u64>,
    #[ts(type = "number | null")]
    pub quota_limit: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ChatStorageOutcomeView {
    Restored {
        restored: u32,
        missed: u32,
    },
    Quota {
        #[ts(type = "number")]
        used: u64,
        #[ts(type = "number")]
        quota: u64,
    },
    Failed {
        code: ChatStorageErrorCode,
    },
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatStorageSummaryView {
    pub mode: ChatStorageMode,
    pub lapsed: bool,
    #[ts(type = "number")]
    pub used: u64,
    #[ts(type = "number")]
    pub reserved: u64,
    #[ts(type = "number")]
    pub quota: u64,
    #[ts(type = "number")]
    pub free: u64,
    pub share_milli: u16,
    pub pct: u8,
    pub ring_tone: ChatRingTone,
    pub ring_heat: u8,
    pub full: bool,
    pub files: u32,
    pub anything: bool,
    pub star: bool,
    pub restore_window_s: u32,
    pub conversations: Vec<ChatStorageConvRowView>,
    pub usage_expanded: bool,
    pub usage_hidden_count: u32,
    pub order: MineOrder,
    pub origin: Option<ChatStorageOriginView>,
    pub selected_count: u32,
    #[ts(type = "number")]
    pub selected_bytes: u64,
    pub all_selected: bool,
    pub has_items: bool,
    pub selecting: bool,
    pub usage_error: Option<ChatStorageErrorCode>,
    pub usage_rate_limited: bool,
    pub usage_cooldown_left_s: u32,
    pub items_error: Option<ChatStorageErrorCode>,
    pub items_rate_limited: bool,
    pub items_cooldown_left_s: u32,
    pub more_loading: bool,
    pub more_error: bool,
    #[ts(type = "number")]
    pub cache_bytes: u64,
    pub cache_loading: bool,
    pub cache_clearing: bool,
    #[ts(type = "number | null")]
    pub cache_freed: Option<u64>,
    pub cache_failed: bool,
    pub undo: Option<ChatStorageUndoView>,
    pub outcome: Option<ChatStorageOutcomeView>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatStorageItemsView {
    pub items: Vec<ChatStored>,
    pub more: bool,
    pub loading: bool,
    pub loaded: bool,
    pub filtered: bool,
}

pub(crate) fn storage_error_code(error: &ChatError) -> ChatStorageErrorCode {
    match error {
        ChatError::ReadLimited => ChatStorageErrorCode::ReadLimited,
        ChatError::RequestLimit
        | ChatError::Busy { .. }
        | ChatError::SlowMode { .. }
        | ChatError::SendLimited => ChatStorageErrorCode::RequestLimit,
        ChatError::Offline => ChatStorageErrorCode::Offline,
        ChatError::Invalid => ChatStorageErrorCode::Invalid,
        ChatError::QuotaExceeded { .. } => ChatStorageErrorCode::QuotaExceeded,
        _ => ChatStorageErrorCode::Generic,
    }
}

pub(crate) fn is_rate_limit(code: Option<ChatStorageErrorCode>) -> bool {
    matches!(
        code,
        Some(ChatStorageErrorCode::ReadLimited | ChatStorageErrorCode::RequestLimit)
    )
}

pub(crate) fn cooldown_left_s(until: Option<Millis>, now: Millis) -> u32 {
    let Some(until) = until else {
        return 0;
    };
    let left = until.saturating_sub(now);
    if left <= 0 {
        0
    } else {
        ((left + 999) / 1000) as u32
    }
}
