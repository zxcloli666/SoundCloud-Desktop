use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(rename_all = "snake_case")]
pub struct StorageRelocateProgress {
    pub files: usize,
    #[serde(alias = "totalFiles")]
    pub total_files: usize,
    #[ts(type = "number")]
    pub bytes: u64,
    #[ts(type = "number")]
    #[serde(alias = "totalBytes")]
    pub total_bytes: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(rename_all = "snake_case")]
pub struct StorageLocationInfo {
    pub path: String,
    #[serde(alias = "defaultPath")]
    pub default_path: String,
    #[serde(alias = "isDefault")]
    pub is_default: bool,
    #[serde(alias = "unavailablePath")]
    pub unavailable_path: Option<String>,
    #[serde(alias = "pendingPath")]
    pub pending_path: Option<String>,
    pub relocating: bool,
    pub progress: Option<StorageRelocateProgress>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
#[ts(rename_all = "snake_case")]
pub struct StorageRelocateArgs {
    pub target: Option<String>,
    #[serde(alias = "moveFiles")]
    pub move_files: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(rename_all = "snake_case")]
pub struct StoragePickResult {
    pub picked: String,
    #[serde(alias = "targetPath")]
    pub target_path: String,
}
