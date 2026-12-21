use std::collections::BTreeMap;

use sc_chat::{MediaKind, Millis};
use sc_chat_app::{ChatAlbumBox, ChatAttachGate};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub use super::types_storage::{
    ChatRingTone, ChatStorageConvRowView, ChatStorageDeleteAllView, ChatStorageDeleteConfirmView,
    ChatStorageErrorCode, ChatStorageItemsView, ChatStorageMeterView, ChatStorageMode,
    ChatStorageOriginView, ChatStorageOutcomeView, ChatStorageSummaryView, ChatStorageThumbView,
    ChatStorageUndoView, UI_CHAT_STORAGE_ITEMS_KEY, UI_CHAT_STORAGE_METER_KEY,
    UI_CHAT_STORAGE_PICK_FAMILY, UI_CHAT_STORAGE_SUMMARY_KEY,
};

pub const UI_CHAT_UPLOAD_INDEX_KEY: &str = "ui.chat_upload_index";
pub const UI_CHAT_MEDIA_OVERLAYS_KEY: &str = "ui.chat_media_overlays";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatTrayMetaView {
    pub id: String,
    pub conv_id: String,
    pub kind: MediaKind,
    pub chat_title: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatStagedGroupView {
    pub album_id: String,
    pub ids: Vec<String>,
    pub done: u32,
    pub total: u32,
    pub failed: u32,
    pub first_failed_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatPendingAlbumView {
    pub album_id: String,
    pub conv_id: String,
    pub ids: Vec<String>,
    pub album: ChatAlbumBox,
    pub done: u32,
    pub total: u32,
    pub failed: u32,
    pub first_failed_id: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatAvatarWorkView {
    pub upload_id: Option<String>,
    pub applying: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatUploadIndexView {
    pub tray_ids: Vec<String>,
    pub tray_meta: Vec<ChatTrayMetaView>,
    pub tray_total: u32,
    pub tray_done: u32,
    pub tray_failed: u32,
    pub tray_has_waiting: bool,
    pub tray_open: bool,
    pub staged_by_conv: BTreeMap<String, ChatStagedGroupView>,
    pub pending_by_album: BTreeMap<String, ChatPendingAlbumView>,
    pub avatar_by_conv: BTreeMap<String, ChatAvatarWorkView>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatViewerItem {
    pub media_id: String,
    pub conv_id: String,
    pub client_id: String,
    pub seq: Option<i64>,
    pub author: String,
    pub author_name: String,
    #[ts(type = "number")]
    pub at: Millis,
    pub position: u32,
    pub count: u32,
    pub width: u32,
    pub height: u32,
    pub motion: bool,
    pub src: String,
    pub thumb: String,
    pub placeholder: Option<String>,
    pub motion_src: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatViewerView {
    pub conv_id: String,
    pub items: Vec<ChatViewerItem>,
    pub index: usize,
    pub more: bool,
    pub loading_older: bool,
    pub zoomed: bool,
    pub can_jump: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatGateNoteView {
    pub conv_id: String,
    pub gate: ChatAttachGate,
    pub room_host: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatAlbumUndoView {
    pub conv_id: String,
    pub album_id: String,
    #[ts(type = "number")]
    pub until_ms: Millis,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatMediaOverlaysView {
    pub viewer: Option<ChatViewerView>,
    pub gate_note: Option<ChatGateNoteView>,
    pub album_undo: Option<ChatAlbumUndoView>,
    pub delete_confirm: Option<ChatStorageDeleteConfirmView>,
    pub delete_all_confirm: Option<ChatStorageDeleteAllView>,
}
