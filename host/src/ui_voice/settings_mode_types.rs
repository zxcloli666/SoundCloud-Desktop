use scd_voice_agent::{
    QWEN_CATALOG, VoiceEndpointCompat, VoiceHardwareInfo, VoiceLanguage, VoiceLlmSource, VoiceMode,
    VoiceModelFit, VoiceModelId, VoiceModelState, cached_hardware, fit_for,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const UI_VOICE_MODE_KEY: &str = "ui.voice_mode";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct VoiceQwenOptionUi {
    pub id: VoiceModelId,
    pub tier: String,
    pub params: String,
    #[ts(type = "number")]
    pub size_bytes: u64,
    #[ts(type = "number")]
    pub done_bytes: u64,
    #[ts(type = "number")]
    pub min_vram_bytes: u64,
    pub quality: u8,
    pub fit: VoiceModelFit,
    pub recommended: bool,
    pub selected: bool,
    pub state: VoiceModelState,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct VoiceModeOptionUi {
    pub mode: VoiceMode,
    pub selected: bool,
    #[ts(type = "number")]
    pub disk_bytes: u64,
    pub stt_local: bool,
    pub llm_source: String,
    pub tts_local: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct VoiceModeSettingsUiView {
    pub mode: VoiceMode,
    pub options: Vec<VoiceModeOptionUi>,
    pub pc_llm_enabled: bool,
    pub custom_source: VoiceLlmSource,
    pub selected_qwen: VoiceModelId,
    pub qwen_models: Vec<VoiceQwenOptionUi>,
    pub hardware: VoiceHardwareInfo,
    pub llama_running: bool,
    pub llama_model: Option<String>,
    pub llama_engine_available: bool,
    pub endpoint_compat: VoiceEndpointCompat,
    pub endpoint_base_url: String,
    pub endpoint_model: String,
    pub has_api_key: bool,
    pub endpoint_configured: bool,
    pub language: VoiceLanguage,
}

impl Default for VoiceModeSettingsUiView {
    fn default() -> Self {
        let hw = cached_hardware().cloned().unwrap_or_default();
        let selected_qwen = hw.recommended_qwen;
        let qwen_models = QWEN_CATALOG
            .iter()
            .map(|spec| VoiceQwenOptionUi {
                id: spec.id,
                tier: spec.tier.to_owned(),
                params: spec.params.to_owned(),
                size_bytes: spec.size_bytes,
                done_bytes: 0,
                min_vram_bytes: spec.min_vram_bytes,
                quality: spec.quality,
                fit: fit_for(spec, &hw),
                recommended: spec.id == hw.recommended_qwen,
                selected: spec.id == selected_qwen,
                state: VoiceModelState::Missing,
            })
            .collect();
        Self {
            mode: VoiceMode::Pc,
            options: Vec::new(),
            pc_llm_enabled: true,
            custom_source: VoiceLlmSource::LocalQwen,
            selected_qwen,
            qwen_models,
            hardware: hw,
            llama_running: false,
            llama_model: None,
            llama_engine_available: false,
            endpoint_compat: VoiceEndpointCompat::Openai,
            endpoint_base_url: String::new(),
            endpoint_model: String::new(),
            has_api_key: false,
            endpoint_configured: false,
            language: VoiceLanguage::Ru,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct VoiceModeArgs {
    pub mode: VoiceMode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct VoiceLlmSourceArgs {
    pub source: VoiceLlmSource,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct VoiceSelectQwenArgs {
    pub id: VoiceModelId,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct VoiceEndpointSaveArgs {
    pub compat: VoiceEndpointCompat,
    pub base_url: String,
    pub model: String,
    #[serde(default)]
    pub api_key: Option<String>,
}
