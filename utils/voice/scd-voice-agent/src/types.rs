use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::voices::{DEFAULT_VOICE, VoiceGender, voice_gender};

pub const DEFAULT_QWEN_LLM: &str = "qwen-llm-4b";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum VoiceMode {
    Server,
    Hybrid,
    #[default]
    Pc,
    Custom,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum VoiceLlmSource {
    #[default]
    LocalQwen,
    Endpoint,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum VoiceEndpointCompat {
    #[default]
    Openai,
    Claude,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct VoiceEndpointConfig {
    pub compat: VoiceEndpointCompat,
    pub base_url: String,
    pub model: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct VoiceLlmConfig {
    pub source: VoiceLlmSource,
    pub qwen_model: String,
    pub endpoint: VoiceEndpointConfig,
}

impl Default for VoiceLlmConfig {
    fn default() -> Self {
        Self {
            source: VoiceLlmSource::default(),
            qwen_model: DEFAULT_QWEN_LLM.to_owned(),
            endpoint: VoiceEndpointConfig::default(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum VoiceLanguage {
    Ru,
    En,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum VoiceHeadsetGesture {
    Off,
    Double,
    Triple,
    Next,
    Previous,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum VoiceListenMode {
    Chosen,
    WhereISpeak,
    Everywhere,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum VoiceSpeakMode {
    WithMusic,
    Device,
    WhereIListen,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum VoiceEchoMode {
    Auto,
    On,
    Off,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum VoiceAddress {
    Informal,
    Formal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum VoiceRelationRole {
    Friend,
    Assistant,
    Butler,
    Mentor,
    Own,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
pub struct VoiceWakeConfig {
    pub on: bool,
    pub sensitivity: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
pub struct VoiceActivationConfig {
    pub hotkey: Option<String>,
    pub hold: bool,
    pub headset: VoiceHeadsetGesture,
    pub wake: VoiceWakeConfig,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
pub struct VoiceListenConfig {
    pub mode: VoiceListenMode,
    pub devices: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
pub struct VoiceSpeakConfig {
    pub mode: VoiceSpeakMode,
    pub device: Option<String>,
    pub voice: String,
    pub speed: f64,
    pub pitch: f64,
    pub replies: bool,
    pub server: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
pub struct VoiceBoostsConfig {
    pub artists: Vec<String>,
    pub spoken: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
pub struct VoiceListenerConfig {
    pub gender: Option<VoiceGender>,
    pub name: String,
    pub address: Option<VoiceAddress>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
pub struct VoiceRelationConfig {
    pub role: Option<VoiceRelationRole>,
    pub own: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
pub struct VoiceFollowConfig {
    pub after: f64,
    pub talk: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
pub struct VoiceConfig {
    pub enabled: bool,
    #[serde(default)]
    pub mode: VoiceMode,
    #[serde(default)]
    pub custom_llm: VoiceLlmConfig,
    pub language: VoiceLanguage,
    pub activation: VoiceActivationConfig,
    pub listen: VoiceListenConfig,
    pub speak: VoiceSpeakConfig,
    pub duck: f64,
    pub echo: VoiceEchoMode,
    pub llm: bool,
    pub boosts: VoiceBoostsConfig,
    pub listener: VoiceListenerConfig,
    pub relation: VoiceRelationConfig,
    pub follow: VoiceFollowConfig,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
pub struct VoiceConfigView {
    #[serde(flatten)]
    #[ts(flatten)]
    pub config: VoiceConfig,
    pub gender: VoiceGender,
}

pub fn default_hotkey() -> &'static str {
    if cfg!(target_os = "macos") {
        "Shift+Super+Space"
    } else {
        "Control+Shift+Space"
    }
}

impl VoiceConfig {
    pub fn defaults(language: VoiceLanguage) -> Self {
        Self {
            enabled: false,
            mode: VoiceMode::default(),
            custom_llm: VoiceLlmConfig::default(),
            language,
            activation: VoiceActivationConfig {
                hotkey: Some(default_hotkey().to_owned()),
                hold: true,
                headset: VoiceHeadsetGesture::Off,
                wake: VoiceWakeConfig {
                    on: false,
                    sensitivity: 0.5,
                },
            },
            listen: VoiceListenConfig {
                mode: VoiceListenMode::Chosen,
                devices: Vec::new(),
            },
            speak: VoiceSpeakConfig {
                mode: VoiceSpeakMode::WithMusic,
                device: None,
                voice: DEFAULT_VOICE.to_owned(),
                speed: 1.0,
                pitch: 0.0,
                replies: true,
                server: false,
            },
            duck: 0.3,
            echo: VoiceEchoMode::Auto,
            llm: true,
            boosts: VoiceBoostsConfig {
                artists: Vec::new(),
                spoken: Vec::new(),
            },
            listener: VoiceListenerConfig {
                gender: None,
                name: String::new(),
                address: None,
            },
            relation: VoiceRelationConfig {
                role: None,
                own: String::new(),
            },
            follow: VoiceFollowConfig {
                after: 5.0,
                talk: 20.0,
            },
        }
    }

    pub fn view(&self) -> VoiceConfigView {
        VoiceConfigView {
            config: self.clone(),
            gender: voice_gender(&self.speak.voice),
        }
    }
}

impl Default for VoiceConfig {
    fn default() -> Self {
        Self::defaults(VoiceLanguage::En)
    }
}
