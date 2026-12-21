use scd_hotkeys::{ChordProblem, HotkeyAction};
use scd_voice_agent::{
    HEADSET_LEARN_FOR, NOTE_MAX, NOTES_CAP, VoiceCredit, VoiceCreditGroup, VoiceGender,
    VoiceHeadsetGesture, VoiceHotkey, VoiceLanguage, VoiceLlmSource, VoiceMode,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const UI_VOICE_HERO_KEY: &str = "ui.voice_hero";
pub const UI_VOICE_MODELS_SUMMARY_KEY: &str = "ui.voice_models_summary";
pub const UI_VOICE_ACTIVATION_KEY: &str = "ui.voice_settings_activation";
pub const UI_VOICE_MICS_KEY: &str = "ui.voice_settings_mics";
pub const UI_VOICE_VOICES_KEY: &str = "ui.voice_settings_voices";
pub const UI_VOICE_YOU_KEY: &str = "ui.voice_settings_you";
pub const UI_VOICE_MEMORY_KEY: &str = "ui.voice_settings_memory";
pub const UI_VOICE_HISTORY_KEY: &str = "ui.voice_settings_history";
pub const UI_VOICE_CREDITS_KEY: &str = "ui.voice_settings_credits";

pub const HISTORY_SHOWN_DEFAULT: u32 = 6;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum VoiceOrbMode {
    Off,
    Idle,
    Listening,
    Thinking,
    Speaking,
    Error,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum VoiceHeroState {
    Missing,
    Off,
    Downloading,
    Broken,
    Models,
    Ready,
    Listening,
    Thinking,
    Asking,
    Speaking,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct VoiceHeroUiView {
    pub star: bool,
    pub enabled: bool,
    pub mode: VoiceMode,
    pub custom_source: VoiceLlmSource,
    pub endpoint_configured: bool,
    pub wake_supported: bool,
    pub chat_enabled: bool,
    pub language: VoiceLanguage,
    pub engine_missing: bool,
    pub models_ready: bool,
    pub orb_mode: VoiceOrbMode,
    pub hero_state: VoiceHeroState,
    pub can_talk: bool,
    pub listening: bool,
    pub live_speech: bool,
    pub thinking: bool,
    pub voice_gender: VoiceGender,
    pub hotkey: Option<String>,
    pub hold: bool,
    pub input: Option<String>,
}

impl Default for VoiceHeroUiView {
    fn default() -> Self {
        Self {
            star: false,
            enabled: false,
            mode: VoiceMode::Pc,
            custom_source: VoiceLlmSource::LocalQwen,
            endpoint_configured: false,
            wake_supported: true,
            chat_enabled: true,
            language: VoiceLanguage::Ru,
            engine_missing: false,
            models_ready: true,
            orb_mode: VoiceOrbMode::Off,
            hero_state: VoiceHeroState::Off,
            can_talk: false,
            listening: false,
            live_speech: false,
            thinking: false,
            voice_gender: VoiceGender::Female,
            hotkey: None,
            hold: true,
            input: None,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct VoiceModelsSummaryUiView {
    pub required: u32,
    pub ready: u32,
    pub missing: u32,
    pub downloading: bool,
    #[ts(type = "number")]
    pub done: u64,
    #[ts(type = "number")]
    pub total: u64,
    pub percent: u8,
    #[ts(type = "number")]
    pub missing_bytes: u64,
    #[ts(type = "number")]
    pub on_disk: u64,
    pub broken: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct VoiceHotkeyProblemView {
    pub problem: ChordProblem,
    pub duplicate_action: Option<HotkeyAction>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum VoiceHeadsetPhase {
    Off,
    Bound,
    Learning,
    Single,
    Learned,
    Missed,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct VoiceWakeHourUi {
    pub ok_pct: u8,
    pub bad_pct: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct VoiceTimeoutOptionUi {
    pub seconds: u32,
    pub selected: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct VoiceActivationSettingsUiView {
    pub hotkey: Option<String>,
    pub hold: bool,
    pub hotkey_status: Option<VoiceHotkey>,
    pub hotkey_problem: Option<VoiceHotkeyProblemView>,
    pub headset: VoiceHeadsetGesture,
    pub headset_on: bool,
    pub headset_phase: VoiceHeadsetPhase,
    pub headset_learn_ms: u32,
    pub headset_dots: u8,
    pub wake_supported: bool,
    pub wake_on: bool,
    pub wake_sensitivity: f64,
    pub echo_off: bool,
    pub wake_names: Vec<String>,
    pub wake_false_today: u32,
    pub wake_false_warn: bool,
    pub wake_hours: Vec<VoiceWakeHourUi>,
    pub follow_after: u32,
    pub follow_after_options: Vec<VoiceTimeoutOptionUi>,
    pub follow_talk: u32,
    pub follow_talk_options: Vec<VoiceTimeoutOptionUi>,
}

impl Default for VoiceActivationSettingsUiView {
    fn default() -> Self {
        Self {
            hotkey: None,
            hold: true,
            hotkey_status: None,
            hotkey_problem: None,
            headset: VoiceHeadsetGesture::Off,
            headset_on: false,
            headset_phase: VoiceHeadsetPhase::Off,
            headset_learn_ms: HEADSET_LEARN_FOR.as_millis() as u32,
            headset_dots: 0,
            wake_supported: true,
            wake_on: false,
            wake_sensitivity: 0.5,
            echo_off: false,
            wake_names: Vec::new(),
            wake_false_today: 0,
            wake_false_warn: false,
            wake_hours: vec![VoiceWakeHourUi::default(); 24],
            follow_after: 5,
            follow_after_options: Vec::new(),
            follow_talk: 20,
            follow_talk_options: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct VoiceMemorySettingsUiView {
    pub notes: Vec<String>,
    pub count: u32,
    pub cap: u32,
    pub note_max: u32,
    pub full: bool,
    pub armed: bool,
}

impl Default for VoiceMemorySettingsUiView {
    fn default() -> Self {
        Self {
            notes: Vec::new(),
            count: 0,
            cap: NOTES_CAP as u32,
            note_max: NOTE_MAX as u32,
            full: false,
            armed: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct VoiceCreditGroupUi {
    pub group: VoiceCreditGroup,
    pub items: Vec<VoiceCredit>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct VoiceCreditsSettingsUiView {
    pub total: u32,
    pub groups: Vec<VoiceCreditGroupUi>,
}
