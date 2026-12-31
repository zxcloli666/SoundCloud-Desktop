use sc_library::{PlaylistPlace, Visibility};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const UI_PLAYLIST_PICKER_KEY: &str = "ui.playlist_picker";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct PickerPlaylistItem {
    pub urn: String,
    pub title: String,
    pub cover_raw: Option<String>,
    #[ts(type = "number")]
    pub track_count: u64,
    pub sharing: Option<String>,
    pub inside: bool,
    pub busy: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct PlaylistPickerView {
    pub open: bool,
    pub track_urn: Option<String>,
    pub track_urns: Vec<String>,
    #[ts(type = "number")]
    pub track_count: usize,
    pub track_title: String,
    pub track_artist: String,
    pub track_cover: Option<String>,
    pub query: String,
    pub place: String,
    pub loading: bool,
    pub more: bool,
    pub taken: bool,
    pub creating: bool,
    pub playlists: Vec<PickerPlaylistItem>,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct PickerQueryArgs {
    pub query: String,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct PickerToggleArgs {
    pub playlist: String,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct PickerCreateArgs {
    pub title: String,
    pub sharing: Visibility,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct PickerPlaceArgs {
    pub place: PlaylistPlace,
}
