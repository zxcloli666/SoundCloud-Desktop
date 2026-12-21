use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const UI_LYRICS_PANEL_KEY: &str = "ui.lyrics_panel";

pub const LYRICS_SPLIT_MIN: f64 = 0.32;
pub const LYRICS_SPLIT_MAX: f64 = 0.68;
pub const LYRICS_SPLIT_DEFAULT: f64 = 0.50;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum LyricsPanelTab {
    #[default]
    Lyrics,
    Comments,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct LyricsPanelView {
    pub open: bool,
    pub tab: LyricsPanelTab,
    pub right_panel_open: bool,
    pub split_ratio: f64,
    pub cover_box_opacity: f64,
    pub urn: Option<String>,
    pub lyrics_key: Option<String>,
    pub is_local: bool,
}

impl Default for LyricsPanelView {
    fn default() -> Self {
        Self {
            open: false,
            tab: LyricsPanelTab::Lyrics,
            right_panel_open: true,
            split_ratio: LYRICS_SPLIT_DEFAULT,
            cover_box_opacity: 1.0,
            urn: None,
            lyrics_key: None,
            is_local: false,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct LyricsPanelOpenArgs {
    #[serde(default)]
    pub tab: Option<LyricsPanelTab>,
    #[serde(default)]
    pub right_panel_open: Option<bool>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct LyricsPanelTabArgs {
    pub tab: LyricsPanelTab,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct LyricsPanelRightArgs {
    pub open: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct LyricsPanelSplitArgs {
    pub ratio: f64,
}

pub(crate) fn clamp_split(ratio: f64) -> f64 {
    if !ratio.is_finite() {
        return LYRICS_SPLIT_DEFAULT;
    }
    ratio.clamp(LYRICS_SPLIT_MIN, LYRICS_SPLIT_MAX)
}
