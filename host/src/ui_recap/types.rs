use sc_recap::{RecapActKind, RecapData, RecapStatus, RecapWindowStatus};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const UI_RECAP_KEY: &str = "ui.recap";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum RecapMode {
    #[default]
    Story,
    Explorer,
    Studio,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum RecapExplorerTab {
    #[default]
    Galaxy,
    Timeline,
    Charts,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum RecapCardTemplate {
    #[default]
    Passport,
    TopFive,
    SonicMap,
    EraStrip,
    SoundTwin,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum RecapCardAspect {
    #[default]
    Story9x16,
    Portrait4x5,
    Wide16x9,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum RecapQuizKind {
    Track,
    Artist,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(optional_fields = nullable)]
pub struct RecapQuizState {
    pub track_pick: Option<String>,
    pub artist_pick: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(optional_fields = nullable)]
pub struct RecapView {
    pub status: RecapStatus,
    pub logged_in: bool,
    pub window: Option<RecapWindowStatus>,
    pub window_year: Option<i32>,
    pub selected_year: Option<i32>,
    pub available_years: Vec<i32>,
    pub mode: RecapMode,
    pub explorer_tab: RecapExplorerTab,
    pub acts: Vec<RecapActKind>,
    #[ts(type = "number")]
    pub index: usize,
    pub held: bool,
    pub muted: bool,
    pub quiz: RecapQuizState,
    pub card_template: RecapCardTemplate,
    pub card_aspect: RecapCardAspect,
    pub share_copied: bool,
    pub share_saved: bool,
    pub share_text: String,
    pub data: Option<RecapData>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
#[ts(optional_fields = nullable)]
pub struct RecapMountArgs {
    pub mounted: bool,
    #[serde(default)]
    pub year: Option<i32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct RecapModeArgs {
    pub mode: RecapMode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct RecapExplorerTabArgs {
    pub tab: RecapExplorerTab,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct RecapYearArgs {
    pub year: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct RecapStepArgs {
    pub delta: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct RecapGotoArgs {
    #[ts(type = "number")]
    pub index: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct RecapHeldArgs {
    pub held: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct RecapMutedArgs {
    pub muted: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct RecapQuizPickArgs {
    pub kind: RecapQuizKind,
    pub choice: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
#[ts(optional_fields = nullable)]
pub struct RecapStudioArgs {
    #[serde(default)]
    pub template: Option<RecapCardTemplate>,
    #[serde(default)]
    pub aspect: Option<RecapCardAspect>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct RecapShareArgs {
    pub copied: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct RecapSavePngArgs {
    pub filename: String,
    pub png_base64: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct RecapPlayTrackArgs {
    pub urn: String,
}
