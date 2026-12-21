use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const UI_MOMENTS_KEY: &str = "ui.moments";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum MomentsStatus {
    #[default]
    Loading,
    Ready,
    Empty,
    Error,
    LoggedOut,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum MomentRailState {
    Past,
    Current,
    Future,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct MomentRailDot {
    pub urn: String,
    #[ts(type = "number")]
    pub index: usize,
    pub state: MomentRailState,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct MomentPeekView {
    pub urn: String,
    pub title: String,
    pub cover_raw: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct MomentCardView {
    pub urn: String,
    pub title: String,
    pub artist: String,
    pub artist_urn: Option<String>,
    pub artist_route: Option<String>,
    pub cover_raw: Option<String>,
    #[ts(type = "number")]
    pub duration_ms: u64,
    #[ts(type = "number")]
    pub start_ms: u64,
    #[ts(type = "number")]
    pub length_ms: u64,
    pub has_video: bool,
    pub waveform_bars: Vec<f32>,
    pub loading: bool,
    pub handed: bool,
    pub failed: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct MomentsView {
    pub status: MomentsStatus,
    #[ts(type = "number")]
    pub index: usize,
    #[ts(type = "number")]
    pub total: usize,
    pub direction: i8,
    pub current: Option<MomentCardView>,
    pub next: Option<MomentPeekView>,
    pub rail: Vec<MomentRailDot>,
    pub can_prev: bool,
    pub can_next: bool,
}
