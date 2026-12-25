use sc_player::SleepKind;
use serde::Serialize;
use ts_rs::TS;

pub const UI_ACTIVITY_KEY: &str = "ui.activity";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum ActivityKind {
    Bulk,
    Sync,
    Import,
    AutoSync,
    Upload,
    Export,
    Scan,
    Relocate,
    Update,
    LyricsModel,
    LyricsAlign,
    Room,
    Sleep,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum ActivityTone {
    Info,
    Warn,
    Danger,
    Accent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum ActivityStatus {
    Active,
    Waiting,
    Preparing,
    Stopping,
    Error,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ActivityItem {
    pub kind: ActivityKind,
    pub status: ActivityStatus,
    pub tone: ActivityTone,
    pub title: Option<String>,
    pub subtitle: Option<String>,
    pub badge: Option<String>,
    pub id: Option<String>,
    pub done: u64,
    pub total: Option<u64>,
    pub failed: u64,
    pub skipped: u64,
    pub pending: u64,
    pub online_count: u64,
    pub ratio: Option<f64>,
    pub pct: Option<u32>,
    pub indeterminate: bool,
    pub can_cancel: bool,
    pub can_retry: bool,
    pub sleep_kind: Option<SleepKind>,
    pub sleep_ends_at: Option<u64>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ActivityView {
    pub items: Vec<ActivityItem>,
    pub lead_kind: Option<ActivityKind>,
    pub lead_ratio: Option<f64>,
    pub lead_pct: Option<u32>,
    pub has_error: bool,
    pub total_count: usize,
}
