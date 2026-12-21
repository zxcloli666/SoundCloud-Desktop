use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::types::TogetherView;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct TogetherOpenArgs {
    pub open: bool,
    pub view: Option<TogetherView>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct TogetherViewArgs {
    pub view: TogetherView,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct TogetherJoinInputArgs {
    pub input: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct TogetherOpenFilterArgs {
    pub query: Option<String>,
    pub hide_full: Option<bool>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct TogetherBackdropOpenArgs {
    pub open: bool,
}
