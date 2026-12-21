use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const UI_IMPORT_PLAYLISTS_KEY: &str = "ui.import_playlists";
pub const UI_UPLOAD_DIALOG_KEY: &str = "ui.upload_dialog";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ImportPlaylistOption {
    pub urn: String,
    pub title: String,
    #[ts(type = "number")]
    pub track_count: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ImportPlaylistsView {
    pub loading: bool,
    pub items: Vec<ImportPlaylistOption>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct UploadDialogView {
    pub open: bool,
    pub active_id: Option<String>,
    pub signed_in_after_failure: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct UploadOpenArgs {
    pub open: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct ImportPasteArgs {
    pub text: String,
}
