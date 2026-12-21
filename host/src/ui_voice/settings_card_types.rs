use scd_voice_agent::chat::Failure;
use scd_voice_agent::{
    NAME_MAX, NOTE_MAX, NOTES_CAP, OWN_MAX, VoiceAddress, VoiceEchoMode, VoiceGender,
    VoiceHeadsetGesture, VoiceId, VoiceIntent, VoiceLanguage, VoiceListenMode, VoiceMode,
    VoiceModelId, VoiceRelationRole, VoiceRowResult, VoiceSource, VoiceSpeakMode,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::settings_types::HISTORY_SHOWN_DEFAULT;
use super::types::VoiceToolMarkView;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct VoiceMicItemUi {
    pub id: String,
    pub name: String,
    pub transport: String,
    pub default: bool,
    pub bluetooth: bool,
    pub on: bool,
    pub can_toggle: bool,
    pub bt_warning: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct VoiceMicsSettingsUiView {
    pub mode: VoiceListenMode,
    pub echo: VoiceEchoMode,
    pub denied: bool,
    pub has_privacy_url: bool,
    pub inputs: Vec<VoiceMicItemUi>,
    pub rescanning: bool,
}

impl Default for VoiceMicsSettingsUiView {
    fn default() -> Self {
        Self {
            mode: VoiceListenMode::Chosen,
            echo: VoiceEchoMode::Auto,
            denied: false,
            has_privacy_url: cfg!(any(target_os = "macos", target_os = "windows")),
            inputs: Vec::new(),
            rescanning: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct VoiceTileUi {
    pub id: VoiceId,
    pub model: VoiceModelId,
    pub langs: Vec<VoiceLanguage>,
    pub tags: Vec<String>,
    pub has_server: bool,
    pub served: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct VoiceOutputItemUi {
    pub id: String,
    pub name: String,
    pub default: bool,
    pub selected: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct VoiceVoicesSettingsUiView {
    pub mode: VoiceMode,
    pub server_locked: bool,
    pub selected: VoiceId,
    pub has_server: bool,
    pub server: bool,
    pub speed: f64,
    pub pitch: f64,
    pub duck: f64,
    pub replies: bool,
    pub speak_mode: VoiceSpeakMode,
    pub speak_device: Option<String>,
    pub outputs: Vec<VoiceOutputItemUi>,
    pub voices: Vec<VoiceTileUi>,
}

impl Default for VoiceVoicesSettingsUiView {
    fn default() -> Self {
        Self {
            mode: VoiceMode::Pc,
            server_locked: false,
            selected: VoiceId::Loli,
            has_server: true,
            server: false,
            speed: 1.0,
            pitch: 0.0,
            duck: 0.3,
            replies: true,
            speak_mode: VoiceSpeakMode::WithMusic,
            speak_device: None,
            outputs: Vec::new(),
            voices: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct VoiceYouSettingsUiView {
    pub mode: VoiceMode,
    pub llm: bool,
    pub can_talk: bool,
    pub say_hi_busy: bool,
    pub voice_gender: VoiceGender,
    pub listener_gender: Option<VoiceGender>,
    pub listener_address: Option<VoiceAddress>,
    pub implied_address: Option<VoiceAddress>,
    pub listener_name: String,
    pub name_max: u32,
    pub role: Option<VoiceRelationRole>,
    pub own: String,
    pub own_max: u32,
    pub notes_cap: u32,
    pub note_max: u32,
}

impl Default for VoiceYouSettingsUiView {
    fn default() -> Self {
        Self {
            mode: VoiceMode::Pc,
            llm: true,
            can_talk: false,
            say_hi_busy: false,
            voice_gender: VoiceGender::Female,
            listener_gender: None,
            listener_address: None,
            implied_address: None,
            listener_name: String::new(),
            name_max: NAME_MAX as u32,
            role: None,
            own: String::new(),
            own_max: OWN_MAX as u32,
            notes_cap: NOTES_CAP as u32,
            note_max: NOTE_MAX as u32,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct VoiceHistoryReplyUi {
    pub voice: VoiceId,
    pub text: String,
    pub marks: Vec<VoiceToolMarkView>,
    pub show_labels: bool,
    pub failure: Option<Failure>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct VoiceHistoryRowUi {
    pub id: String,
    #[ts(type = "number")]
    pub at: i64,
    pub source: VoiceSource,
    pub heard: String,
    pub intents: Vec<VoiceIntent>,
    pub label: String,
    pub result: VoiceRowResult,
    pub undoable: bool,
    pub reply: Option<VoiceHistoryReplyUi>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct VoiceHistorySettingsUiView {
    pub can_talk: bool,
    pub shown_default: u32,
    pub rows: Vec<VoiceHistoryRowUi>,
}

impl Default for VoiceHistorySettingsUiView {
    fn default() -> Self {
        Self {
            can_talk: false,
            shown_default: HISTORY_SHOWN_DEFAULT,
            rows: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct VoiceRecordHotkeyArgs {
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct VoiceHeadsetEnabledArgs {
    pub on: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct VoiceHeadsetGestureArgs {
    pub gesture: VoiceHeadsetGesture,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct VoiceToggleMicDeviceArgs {
    pub id: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct VoiceSpeakModeArgs {
    pub mode: VoiceSpeakMode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct VoiceTogglePreviewArgs {
    pub voice: VoiceId,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct VoiceRescanArgs {
    #[serde(default)]
    pub silent: bool,
}
