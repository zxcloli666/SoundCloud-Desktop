use sc_chat::Millis;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub use super::presets::{BackdropLuminance, BackdropPresetView, BackdropTone};

pub const UI_CHAT_BACKDROP_FAMILY: &str = "ui_chat_backdrop:";
pub const UI_CHAT_BACKDROP_DIALOG_KEY: &str = "ui.chat_backdrop_dialog";
pub const UI_CHAT_BACKDROP_STORED_KEY: &str = "ui.chat_backdrop_stored";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum BackdropAccess {
    #[default]
    Loading,
    Ready,
    Star,
    Role,
    Pending,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum BackdropScene {
    Room,
    #[default]
    Direct,
    Group,
    #[serde(rename = "self")]
    Saved,
    Public,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum BackdropFace {
    #[default]
    Image,
    Cover,
    Waiting,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum BackdropLock {
    Role,
    Pending,
    Star,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum BackdropDialogKind {
    Picker,
    Report,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum BackdropReportPhase {
    #[default]
    Edit,
    Sending,
    Sent,
    Changed,
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum BackdropFix {
    Retry,
    Star,
    Photo,
    Stored,
    Storage,
    Wait,
    Role,
    None,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum BackdropShownView {
    #[default]
    None,
    Preset {
        id: String,
        tone: BackdropTone,
        light: BackdropLuminance,
    },
    Image {
        #[serde(rename = "convId")]
        conv_id: String,
        #[serde(rename = "mediaId")]
        media_id: String,
        src: String,
        placeholder: String,
        light: BackdropLuminance,
        face: BackdropFace,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct BackdropUploadChipView {
    pub failed: bool,
    pub percent: u8,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct BackdropMenuView {
    pub can_edit: bool,
    pub can_toggle_hide: bool,
    pub hidden: bool,
    pub can_report: bool,
    pub can_clear: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct BackdropInfoRowView {
    pub visible: bool,
    pub access: BackdropAccess,
    pub preset_id: Option<String>,
    pub has_backdrop: bool,
    pub hidden: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ChatBackdropLayerView {
    pub conv_id: String,
    pub shown: BackdropShownView,
    pub held: bool,
    pub motion_fps: u8,
    pub upload_chip: Option<BackdropUploadChipView>,
    pub menu: BackdropMenuView,
    pub info_row: BackdropInfoRowView,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct BackdropProblemView {
    pub code: String,
    pub fix: BackdropFix,
    pub left_s: u32,
    pub time_in_text: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum BackdropPhotoStateView {
    #[default]
    Idle,
    Current {
        src: String,
        #[serde(rename = "mediaId")]
        media_id: String,
    },
    Uploading {
        percent: u8,
    },
    Waiting,
    Failed,
    Cooldown {
        #[serde(rename = "leftS")]
        left_s: u32,
    },
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ChatBackdropDialogView {
    pub kind: Option<BackdropDialogKind>,
    pub scope: Option<String>,
    pub scene: BackdropScene,
    pub conversation_id: Option<String>,
    pub title: String,
    pub cover_raw: Option<String>,
    pub count: Option<u32>,
    pub access: BackdropAccess,
    pub lock: Option<BackdropLock>,
    pub waiting: bool,
    pub presets_enabled: bool,
    pub image_disabled: bool,
    pub image_acts: bool,
    pub current_key: String,
    pub pending_key: Option<String>,
    pub image_src: Option<String>,
    pub presets: Vec<BackdropPresetView>,
    pub photo: BackdropPhotoStateView,
    pub uploading_percent: Option<u8>,
    pub problem: Option<BackdropProblemView>,
    pub can_drop: bool,
    pub stored_open: bool,
    pub report_media_id: Option<String>,
    pub report_hidden: bool,
    pub report_phase: BackdropReportPhase,
    pub report_error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ChatBackdropStoredItemView {
    pub id: String,
    pub conversation_id: String,
    pub thumb: String,
    pub placeholder: Option<String>,
    pub image_src: String,
    pub width: u32,
    pub height: u32,
    #[ts(type = "number")]
    pub bytes: u64,
    pub created_at: Millis,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ChatBackdropStoredView {
    pub open: bool,
    pub loading: bool,
    pub loaded: bool,
    pub failed: bool,
    pub error: Option<String>,
    pub more: bool,
    pub more_loading: bool,
    pub more_error: bool,
    pub items: Vec<ChatBackdropStoredItemView>,
}
