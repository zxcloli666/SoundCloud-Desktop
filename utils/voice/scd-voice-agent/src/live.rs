use serde::Serialize;
use ts_rs::TS;

use crate::history::{VoiceSource, VoiceToolMark};
use crate::ids::VoiceModelId;
use crate::island::VoiceChatPhase;

pub const STATE_KEY: &str = "voice.state";
pub const HEARD_KEY: &str = "voice.heard";
pub const ACCESS_KEY: &str = "voice.access";
pub const DEVICES_KEY: &str = "voice.devices";
pub const MODELS_KEY: &str = "voice.models";
pub const ACTIVATION_KEY: &str = "voice.activation";
pub const PREVIEW_KEY: &str = "voice.preview";
pub const ISLAND_KEY: &str = "voice.island";
pub const UNDO_KEY: &str = "voice.undo";
pub const REPLY_KEY: &str = "voice.reply";
pub const CHAT_KEY: &str = "voice.chat";
pub const MODEL_FAMILY: &str = "voice_model:";
pub const LEVEL_EVENT: &str = "voice.level";
pub const OPEN_NEWS_EVENT: &str = "voice.open_news";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum VoicePhase {
    Idle,
    Listening,
    Thinking,
    Asking,
    Speaking,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
pub struct VoiceError {
    pub code: String,
    pub detail: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
pub struct VoiceState {
    pub phase: VoicePhase,
    pub source: Option<VoiceSource>,
    pub input: Option<String>,
    pub follow: bool,
    pub talking: bool,
    pub error: Option<VoiceError>,
}

impl Default for VoiceState {
    fn default() -> Self {
        Self {
            phase: VoicePhase::Idle,
            source: None,
            input: None,
            follow: false,
            talking: false,
            error: None,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
pub struct VoiceHeard {
    pub partial: String,
    #[serde(rename = "final")]
    #[ts(rename = "final")]
    pub final_text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum VoiceMic {
    Granted,
    Denied,
    Undetermined,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct VoiceAccess {
    pub star: bool,
    pub mic: VoiceMic,
    pub models_ready: bool,
    pub needed: Vec<VoiceModelId>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
pub struct VoiceDevice {
    pub id: String,
    pub name: String,
    pub transport: String,
    pub default: bool,
    pub paired: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
pub struct VoiceDevices {
    pub inputs: Vec<VoiceDevice>,
    pub outputs: Vec<VoiceDevice>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum VoiceModelState {
    Missing,
    Ready,
    Corrupt,
    Downloading,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
pub struct VoiceModelInfo {
    pub id: VoiceModelId,
    pub kind: String,
    pub language: String,
    #[ts(type = "number")]
    pub size: u64,
    pub state: VoiceModelState,
    pub license: String,
    pub needed: bool,
    pub listen: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
pub struct VoiceModels {
    pub models: Vec<VoiceModelInfo>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
pub struct VoiceModelProgress {
    pub state: VoiceModelState,
    #[ts(type = "number")]
    pub done: u64,
    #[ts(type = "number")]
    pub total: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum VoiceHotkey {
    Ok,
    Taken,
    Unsupported,
    Invalid { problem: String },
    Duplicate { action: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
pub struct VoiceHeadsetLearn {
    #[ts(type = "number")]
    pub until: i64,
    pub saw: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct VoiceActivation {
    pub hotkey: Option<VoiceHotkey>,
    pub headset_learn: Option<VoiceHeadsetLearn>,
    pub headset_bound: Option<crate::types::VoiceHeadsetGesture>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
pub struct VoicePreview {
    pub playing: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
pub struct VoiceLevel {
    pub input: String,
    pub rms: f32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
pub struct VoiceUndo {
    pub id: String,
    #[ts(type = "number")]
    pub until: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
pub struct VoiceReply {
    pub id: String,
    pub text: String,
    pub marks: Vec<VoiceToolMark>,
    pub done: bool,
    pub failed: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct VoiceChat {
    pub busy: bool,
    pub phase: Option<VoiceChatPhase>,
    pub talk_mode: bool,
    #[ts(type = "number | null")]
    pub resting_until: Option<i64>,
    #[ts(type = "number | null")]
    pub disarm_until: Option<i64>,
}
