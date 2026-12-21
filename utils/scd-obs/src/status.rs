use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const SLICE_KEY: &str = "obs.status";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum ObsError {
    InUse,
    Failed,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ObsStatus {
    pub running: bool,
    pub port: u16,
    pub error: Option<ObsError>,
    pub txt_error: Option<String>,
    pub preview: String,
}
