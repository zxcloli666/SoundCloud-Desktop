use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "snake_case")]
pub struct PromoListResponse {
    #[ts(type = "Array<Record<string, unknown>>")]
    pub campaigns: Vec<Value>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub(crate) struct PromoIndex {
    #[serde(default)]
    pub version: u32,
    #[serde(default)]
    pub campaigns: Vec<Value>,
}
