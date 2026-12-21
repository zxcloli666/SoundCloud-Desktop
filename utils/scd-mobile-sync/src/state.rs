use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

pub const MOBILE_SYNC_KEY: &str = "desktop.mobile_sync";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(rename = "MobileSyncPhase")]
pub enum Phase {
    #[default]
    Idle,
    NeedsConsent,
    WaitingUser,
    Syncing,
    Done,
    Error,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct MobileSyncState {
    pub phase: Phase,
    #[serde(alias = "canStart")]
    pub can_start: bool,
    pub pending: u32,
    pub synced: u32,
    pub failed: u32,
    #[serde(alias = "allowManualDone")]
    pub allow_manual_done: bool,
    #[serde(alias = "titleKey")]
    pub title_key: Option<String>,
    #[serde(alias = "promptKey")]
    pub prompt_key: Option<String>,
    #[serde(alias = "messageKey")]
    pub message_key: Option<String>,
    pub error: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct ProgressUpdate {
    #[serde(default)]
    pub phase: Option<Phase>,
    #[serde(default)]
    pub pending: Option<u32>,
    #[serde(default)]
    pub synced: Option<u32>,
    #[serde(default)]
    pub failed: Option<u32>,
    #[serde(default)]
    pub allow_manual_done: Option<bool>,
    #[serde(default)]
    pub message_key: Option<String>,
    #[serde(default)]
    pub error: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SyncSnapshot {
    pub mobile_linked: bool,
    pub pending_total: u32,
    #[serde(default)]
    pub pending_by_action: Value,
    #[serde(default)]
    pub last_run_at: Option<i64>,
}
