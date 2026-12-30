use sc_app::PickText;
use sc_cache::{ExportEffects, ExportFormat};
use serde::Deserialize;
use ts_rs::TS;

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct AlbumMountArgs {
    #[serde(default)]
    #[ts(optional)]
    pub id: Option<String>,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct AlbumPlayAllArgs {
    pub shuffle: bool,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct AlbumPlayTrackArgs {
    #[ts(type = "number")]
    pub index: usize,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct AlbumHoverArgs {
    #[serde(default)]
    #[ts(optional)]
    pub urn: Option<String>,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct AlbumExportArgs {
    pub format: ExportFormat,
    #[serde(default)]
    #[ts(optional)]
    pub effects: Option<ExportEffects>,
    #[serde(default)]
    #[ts(optional)]
    pub dialog: Option<PickText>,
}
