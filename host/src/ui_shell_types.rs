use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::ui_settings::SoundSection;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ShellState {
    pub queue_open: bool,
    pub lyrics_open: bool,
    pub shortcuts_open: bool,
    pub sound_open: bool,
    pub sound_section: SoundSection,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct ShellOpenArgs {
    pub open: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct SoundSectionArgs {
    pub section: SoundSection,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum ToastTone {
    Info,
    Ok,
    Warn,
    Bad,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ToastCounts {
    #[ts(type = "number")]
    pub ok: usize,
    #[ts(type = "number")]
    pub total: usize,
    #[ts(type = "number")]
    pub failed: usize,
    #[ts(type = "number")]
    pub skipped: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ShellToast {
    #[ts(type = "number")]
    pub id: u64,
    pub tone: ToastTone,
    pub key: String,
    pub text: Option<String>,
    pub badge: Option<String>,
    pub counts: Option<ToastCounts>,
    pub action_route: Option<String>,
    pub action_key: Option<String>,
    pub action_label: Option<String>,
    pub undo_comment: Option<String>,
    pub undo_playlist: Option<String>,
    pub import_link: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct ToastIdArgs {
    #[ts(type = "number")]
    pub id: u64,
}
