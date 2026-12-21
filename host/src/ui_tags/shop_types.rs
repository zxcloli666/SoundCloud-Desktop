use serde::Deserialize;
use ts_rs::TS;

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(rename_all = "snake_case")]
pub struct CustomTagSubmitArgs {
    pub id: String,
    pub label: String,
    pub gradient: Option<String>,
    pub style: Option<String>,
}
