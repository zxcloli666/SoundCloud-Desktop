use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const UI_SELECTION_KEY: &str = "ui.selection";
pub const UI_SELECTION_FAMILY: &str = "ui_selection:";
pub const GLOBAL_SELECTION_LIST: &str = "global";

pub fn selection_slice_key(list_id: &str) -> String {
    format!("{UI_SELECTION_FAMILY}{list_id}")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum SelectionMode {
    Click,
    Toggle,
    Range,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct SelectionClickArgs {
    #[ts(type = "`ui_selection:${string}`")]
    pub key: String,
    pub urn: String,
    pub mode: SelectionMode,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct SelectionListView {
    pub picked: BTreeMap<String, bool>,
    pub count: usize,
    pub anchor: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct SelectionBarView {
    #[ts(type = "`ui_selection:${string}` | null")]
    pub active_key: Option<String>,
    pub count: usize,
    pub can_shuffle: bool,
    pub can_queue: bool,
}
