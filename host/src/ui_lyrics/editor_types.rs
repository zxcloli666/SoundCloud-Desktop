use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const UI_LYRICS_EDITOR_KEY: &str = "ui.lyrics_editor";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum LyricsEditorTab {
    Find,
    Paste,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum LyricsEditorBusy {
    #[default]
    Idle,
    Reset,
    Paste,
    Apply {
        #[serde(rename = "lrclibId")]
        #[ts(type = "number")]
        lrclib_id: i64,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum LyricsEditorFailure {
    Reset,
    Paste,
    Apply,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct LyricsEditorView {
    pub urn: Option<String>,
    pub tab: Option<LyricsEditorTab>,
    pub busy: LyricsEditorBusy,
    pub failed: Option<LyricsEditorFailure>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LyricsEditorOpenArgs {
    pub urn: String,
    #[serde(default)]
    pub tab: Option<LyricsEditorTab>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LyricsEditorTabArgs {
    pub urn: String,
    pub tab: LyricsEditorTab,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LyricsEditorResetArgs {
    pub urn: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LyricsEditorPasteArgs {
    pub urn: String,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LyricsEditorApplyArgs {
    pub urn: String,
    #[ts(type = "number")]
    pub lrclib_id: i64,
}
