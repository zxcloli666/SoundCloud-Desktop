use sc_app::PickText;
use sc_cache::{ExportEffects, ExportFormat};
use serde::Deserialize;
use ts_rs::TS;

use super::types::{OfflineFilterMode, OfflineSection, OfflineSortMode};

#[derive(Debug, Clone, Default, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct OfflineMountArgs {
    pub active: bool,
    #[serde(default)]
    #[ts(optional)]
    pub section: Option<OfflineSection>,
    #[serde(default)]
    #[ts(optional)]
    pub collection: Option<String>,
}

#[derive(Debug, Clone, Copy, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct OfflineSectionArgs {
    pub section: OfflineSection,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct OfflineQueryArgs {
    pub query: String,
}

#[derive(Debug, Clone, Copy, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct OfflineSortArgs {
    pub sort: OfflineSortMode,
}

#[derive(Debug, Clone, Copy, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct OfflineFilterArgs {
    pub filter: OfflineFilterMode,
}

#[derive(Debug, Clone, Default, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct OfflineScopeArgs {
    #[serde(default)]
    #[ts(optional)]
    pub scope: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct OfflinePlayArgs {
    #[serde(default)]
    #[ts(optional)]
    pub urn: Option<String>,
    #[serde(default)]
    pub shuffle: bool,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct OfflineUrnArgs {
    pub urn: String,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct OfflineReorderArgs {
    pub urns: Vec<String>,
}

#[derive(Debug, Clone, Copy, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct OfflineLimitArgs {
    pub limit_mb: i32,
}

#[derive(Debug, Clone, Copy, Default, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct OfflineClearArgs {
    #[serde(default)]
    pub liked: bool,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct OfflineExportCachedArgs {
    pub format: ExportFormat,
    #[serde(default)]
    #[ts(optional)]
    pub effects: Option<ExportEffects>,
    #[serde(default)]
    #[ts(optional)]
    pub dialog: Option<PickText>,
}
