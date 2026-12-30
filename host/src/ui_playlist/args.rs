use sc_app::PickText;
use sc_cache::{ExportEffects, ExportFormat};
use sc_library::{LibraryArrangeMode, Visibility};
use sc_settings::TrackSort;
use serde::Deserialize;
use ts_rs::TS;

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct PlaylistMountArgs {
    #[serde(default)]
    #[ts(optional)]
    pub urn: Option<String>,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct PlaylistQueryArgs {
    pub query: String,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct PlaylistGenresArgs {
    pub genres: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct PlaylistSortArgs {
    pub sort: TrackSort,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct PlaylistPlayAllArgs {
    pub shuffle: bool,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct PlaylistPlayTrackArgs {
    #[ts(type = "number")]
    pub index: usize,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct PlaylistHoverArgs {
    #[serde(default)]
    #[ts(optional)]
    pub urn: Option<String>,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct PlaylistMoveArgs {
    #[ts(type = "number")]
    pub from: usize,
    #[ts(type = "number")]
    pub to: usize,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct PlaylistRemoveArgs {
    pub track_urn: String,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct PlaylistArrangeArgs {
    pub mode: LibraryArrangeMode,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct PlaylistDropDupesArgs {
    #[ts(type = "Array<number>")]
    pub indices: Vec<usize>,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct PlaylistEditArgs {
    pub title: String,
    pub description: String,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct PlaylistSharingArgs {
    pub sharing: Visibility,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum PlaylistRetryScope {
    Playlist,
    Tracks,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct PlaylistRetryArgs {
    pub scope: PlaylistRetryScope,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct PlaylistExportArgs {
    pub format: ExportFormat,
    #[serde(default)]
    #[ts(optional)]
    pub effects: Option<ExportEffects>,
    #[serde(default)]
    #[ts(optional)]
    pub dialog: Option<PickText>,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct PlaylistUrnArgs {
    pub urn: String,
}

#[derive(Debug, Clone, Default, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct PlaylistUndoArgs {
    #[serde(default)]
    #[ts(optional)]
    pub urn: Option<String>,
}
