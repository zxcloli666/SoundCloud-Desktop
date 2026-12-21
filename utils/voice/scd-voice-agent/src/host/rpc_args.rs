use serde::Deserialize;
use ts_rs::TS;
use voice_engine::Source;

use crate::history::VoiceSource;
use crate::ids::VoiceModelId;
use crate::types::VoiceEndpointCompat;

pub(crate) fn engine_source(source: VoiceSource) -> Source {
    match source {
        VoiceSource::Hotkey => Source::Hotkey,
        VoiceSource::Headset => Source::Headset,
        VoiceSource::Wake => Source::Wake,
        VoiceSource::Button => Source::Button,
        VoiceSource::Hud => Source::Hud,
        VoiceSource::Typed => Source::Typed,
    }
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct VoiceSourceArgs {
    pub source: VoiceSource,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct VoiceTextArgs {
    pub text: String,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct VoiceAnswerArgs {
    pub choice: String,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct VoiceUndoArgs {
    pub id: String,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct VoiceHoldArgs {
    pub on: bool,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct VoiceMeterArgs {
    pub on: bool,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct VoiceModelArgs {
    pub id: VoiceModelId,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct VoicePreviewArgs {
    pub voice: String,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct VoiceApiKeyArgs {
    pub key: String,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct VoiceEndpointTestArgs {
    pub compat: VoiceEndpointCompat,
    #[serde(alias = "baseUrl")]
    pub base_url: String,
    pub model: String,
    #[serde(default)]
    #[serde(alias = "apiKey")]
    pub api_key: Option<String>,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct VoiceEndpointModelsArgs {
    pub compat: VoiceEndpointCompat,
    #[serde(alias = "baseUrl")]
    pub base_url: String,
    #[serde(default)]
    #[serde(alias = "apiKey")]
    pub api_key: Option<String>,
}
