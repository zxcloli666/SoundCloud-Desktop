use sc_diag_app::DiagReportResult;
use scd_hotkeys::{ChordProblem, HotkeyAction};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const UI_SETTINGS_ACTIONS_KEY: &str = "ui.settings_actions";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum CacheClearKind {
    Audio,
    Liked,
    Images,
    Video,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum ScrobbleTokenError {
    Invalid,
    Network,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum ScrobbleUiAction {
    LastfmStart,
    LastfmFinish,
    LastfmCancel,
    DisconnectLastfm,
    DisconnectListenbrainz,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct HotkeyProblemView {
    pub action: HotkeyAction,
    pub problem: ChordProblem,
    pub duplicate_action: Option<HotkeyAction>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct SettingsActionsView {
    pub output_switching: bool,
    pub autostart_saving: bool,
    pub cache_clearing: Option<CacheClearKind>,
    pub cache_likes_starting: bool,
    pub cache_likes_error: Option<String>,
    pub storage_forgetting: bool,
    pub scrobble_refreshing: bool,
    pub scrobble_lfm_busy: bool,
    pub scrobble_lb_connecting: bool,
    pub scrobble_lb_error: Option<ScrobbleTokenError>,
    pub report_sending: bool,
    pub report_result: Option<DiagReportResult>,
    pub report_failed: bool,
    pub hotkey_problem: Option<HotkeyProblemView>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct SettingsOutputArgs {
    #[serde(default)]
    pub device: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct SettingsAutostartArgs {
    pub enabled: bool,
    #[serde(default)]
    #[ts(optional)]
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct SettingsAutostartMinArgs {
    pub start_minimized: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct SettingsClearCacheArgs {
    pub kind: CacheClearKind,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct SettingsRecordHotkeyArgs {
    pub action: HotkeyAction,
    pub code: String,
    #[serde(default)]
    pub ctrl: bool,
    #[serde(default)]
    pub alt: bool,
    #[serde(default)]
    pub shift: bool,
    #[serde(default)]
    pub meta: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct SettingsSetHotkeyArgs {
    pub action: HotkeyAction,
    pub accelerator: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct SettingsLbConnectArgs {
    pub token: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct SettingsScrobbleActionArgs {
    pub action: ScrobbleUiAction,
}
