use sc_chat::{ConversationKind, Millis, UserRef};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum ChatErrorCode {
    Unavailable,
    RequestLimit,
    TooYoung,
    SendLimited,
    SlowMode,
    Busy,
    Offline,
    Disabled,
    SendPaused,
    Muted,
    NotMember,
    Generic,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum ChatDeviceErrorCode {
    TooYoung,
    NotFound,
    Offline,
    Busy,
    Revoked,
    Disabled,
    Generic,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum ChatDeviceActionKind {
    Confirm,
    NotMe,
    Remove,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum ChatRequestAction {
    Accept,
    Decline,
    Block,
    Report,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum ChatAlertActionKind {
    Confirm,
    NotMe,
    DismissLater,
    DismissDone,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum ChatAlertOutcome {
    Confirmed,
    Acknowledged,
    Revoked,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum ChatReportPhase {
    #[default]
    Idle,
    Sending,
    Sent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum ChatRowTimeKind {
    Clock,
    Weekday,
    Day,
    Date,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatRowTimeView {
    pub at: Millis,
    pub kind: ChatRowTimeKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ChatSoonTimeView {
    Clock { at: Millis },
    TomorrowClock { at: Millis },
    DateTime { at: Millis },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ChatRelativeTime {
    Now,
    Minutes { count: i32 },
    Hours { count: i32 },
    Days { count: i32 },
    Date { at: Millis },
    TodayClock { at: Millis },
    DateTime { at: Millis },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum ChatSpanUnit {
    Day,
    Hour,
    Minute,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatSpanPart {
    pub unit: ChatSpanUnit,
    pub count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatCountdownView {
    pub target_at: Millis,
    pub expired: bool,
    pub progress_milli: u16,
    pub parts: Vec<ChatSpanPart>,
    pub short: ChatSpanPart,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatKeychainUiView {
    pub retries: u32,
    pub pending: bool,
    pub failed: bool,
    pub reset_open: bool,
    pub reset_busy: bool,
    pub reset_failed: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatNewChatUiView {
    pub open: bool,
    pub session: u32,
    pub picked: Vec<UserRef>,
    pub is_group: bool,
    pub full: bool,
    pub can_submit: bool,
    pub busy: bool,
    pub error: Option<ChatErrorCode>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatDeleteTargetView {
    pub id: String,
    pub title: Option<String>,
    pub kind: ConversationKind,
    pub can_delete_for_everyone: bool,
    pub busy: bool,
    pub error: Option<ChatErrorCode>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatReportTargetView {
    pub conv_id: String,
    pub name: String,
    pub user_id: Option<String>,
    #[ts(type = "number")]
    pub seq_from: i64,
    #[ts(type = "number")]
    pub seq_to: i64,
    pub phase: ChatReportPhase,
    pub error: Option<ChatErrorCode>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatModalsUiView {
    pub new_chat: ChatNewChatUiView,
    pub delete_target: Option<ChatDeleteTargetView>,
    pub report_target: Option<ChatReportTargetView>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatToastsUiView {
    pub replying_conv: Option<String>,
    pub busy: bool,
    pub error: Option<ChatErrorCode>,
}
