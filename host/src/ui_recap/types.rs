use sc_library::{RecapSlideKind, RecapSummary};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const UI_RECAP_KEY: &str = "ui.recap";

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RecapView {
    pub loading: bool,
    pub error: bool,
    pub logged_in: bool,
    pub ready: bool,
    pub year: i32,
    pub next_year: i32,
    #[ts(type = "number")]
    pub index: usize,
    pub held: bool,
    pub slides: Vec<RecapSlideKind>,
    pub summary: Option<RecapSummary>,
    pub share_copied: bool,
    pub share_text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct RecapMountArgs {
    pub mounted: bool,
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
pub struct RecapShareArgs {
    pub copied: bool,
}
