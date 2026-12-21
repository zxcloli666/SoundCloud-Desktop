use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const UI_SETTINGS_SEARCH_KEY: &str = "ui.settings_search";
pub const UI_SETTINGS_STORAGE_KEY: &str = "ui.settings_storage";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum SoundSection {
    #[default]
    Main,
    Eq,
    Effects,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum SettingsSearchKind {
    Section,
    Card,
    Row,
    Pointer,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct SettingsSearchHit {
    pub id: String,
    pub kind: SettingsSearchKind,
    pub category: String,
    pub title: String,
    pub path: Vec<String>,
    pub desc: String,
    pub desc_matched: bool,
    pub titles: Vec<String>,
    pub card_titles: Vec<String>,
    pub trigger: Option<String>,
    pub sound: Option<SoundSection>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct SettingsSearchView {
    pub query: String,
    pub results: Vec<SettingsSearchHit>,
    pub settings_count: u32,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct SettingsTranscodeView {
    pub ffmpeg: String,
    pub incoming: u32,
    #[ts(type = "number")]
    pub incoming_bytes: u64,
    pub transcoding: u32,
    pub clean: u32,
    #[ts(type = "number")]
    pub clean_bytes: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct SettingsStorageView {
    #[ts(type = "number")]
    pub audio_bytes: u64,
    #[ts(type = "number")]
    pub liked_bytes: u64,
    #[ts(type = "number")]
    pub image_bytes: u64,
    #[ts(type = "number")]
    pub video_bytes: u64,
    #[ts(type = "number")]
    pub total_bytes: u64,
    pub transcode: SettingsTranscodeView,
    pub loading: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct SettingsMountArgs {
    pub active: bool,
    #[serde(default)]
    pub page: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct SettingsSearchArgs {
    pub query: String,
    #[serde(default)]
    pub voice_visible: Option<bool>,
}
