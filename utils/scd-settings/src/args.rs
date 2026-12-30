use serde::Deserialize;
use ts_rs::TS;

use crate::columns::TrackColumnId;
use crate::enums::{PerfMode, ThemePreset};
use crate::hotkeys::HotkeyAction;
use crate::layouts::{LayoutEntry, LayoutScope};
use crate::pins::{PinnedArtist, PinnedPlaylist};

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub(crate) struct ColorArgs {
    pub color: String,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub(crate) struct PresetArgs {
    pub preset: ThemePreset,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub(crate) struct PerfModeArgs {
    pub mode: PerfMode,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub(crate) struct TrackColumnArgs {
    pub id: TrackColumnId,
    pub width: Option<f64>,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub(crate) struct PinPlaylistArgs {
    pub playlist: PinnedPlaylist,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub(crate) struct UrnArgs {
    pub urn: String,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub(crate) struct RenamePlaylistArgs {
    pub urn: String,
    pub title: String,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub(crate) struct ReorderPlaylistsArgs {
    pub urns: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub(crate) struct ReorderArtistsArgs {
    pub ids: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub(crate) struct ArtistArgs {
    pub artist: PinnedArtist,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub(crate) struct IdArgs {
    pub id: String,
}

#[derive(Debug, Clone, serde::Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct HotkeyArgs {
    pub action: HotkeyAction,
    pub accelerator: String,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub(crate) struct SetLayoutArgs {
    pub scope: LayoutScope,
    pub entries: Vec<LayoutEntry>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ScaleNotice {
    #[serde(alias = "uiScale")]
    pub ui_scale: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum ScaleStep {
    In,
    Out,
    Reset,
}

#[derive(Debug, Clone, Copy, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub(crate) struct ScaleStepArgs {
    pub action: ScaleStep,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub(crate) struct LayoutScopeArgs {
    pub scope: LayoutScope,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub(crate) struct FolderCreateArgs {
    pub name: String,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub(crate) struct FolderRenameArgs {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub(crate) struct FolderAssignArgs {
    pub folder_id: Option<String>,
    pub urn: String,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub(crate) struct FolderReorderArgs {
    pub ids: Vec<String>,
}
