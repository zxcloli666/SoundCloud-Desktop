use sc_app::Store;
use scd_voice_agent::{
    LLM_STATUS_KEY, MODEL_FAMILY, MODELS_KEY, QWEN_CATALOG, VOICE_CATALOG, VoiceEndpointCompat,
    VoiceHardwareInfo, VoiceLanguage, VoiceLlmSource, VoiceLlmStatus, VoiceMode, VoiceModelFit,
    VoiceModelId, VoiceModelState, cached_hardware, fit_for, voice_id_of,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::build_parts::read_value;
use super::settings_build::read_config;

pub const UI_VOICE_MODE_KEY: &str = "ui.voice_mode";

const FALLBACK_VAD: u64 = 643_854;
const FALLBACK_ASR_RU: u64 = 28_833_045 + 229_343_109;
const FALLBACK_ASR_EN: u64 = 75_220_808 + 661_296_952;
const FALLBACK_KOKORO: u64 = 353_762_203;
const FALLBACK_QWEN_TTS: u64 = 291_150_624 + 1_182_631_008 + 7_503_864;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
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
#[serde(rename_all = "camelCase")]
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
#[serde(rename_all = "camelCase")]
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
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct VoiceModeArgs {
    pub mode: VoiceMode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct VoiceLlmSourceArgs {
    pub source: VoiceLlmSource,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct VoiceSelectQwenArgs {
    pub id: VoiceModelId,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct VoiceEndpointSaveArgs {
    pub compat: VoiceEndpointCompat,
    pub base_url: String,
    pub model: String,
    #[serde(default)]
    pub api_key: Option<String>,
}

fn parse_state(raw: &str) -> VoiceModelState {
    match raw {
        "ready" => VoiceModelState::Ready,
        "partial" => VoiceModelState::Partial,
        "corrupt" => VoiceModelState::Corrupt,
        "downloading" => VoiceModelState::Downloading,
        _ => VoiceModelState::Missing,
    }
}

fn model_entry<'a>(models: &'a [Value], id: &str) -> Option<&'a Value> {
    models
        .iter()
        .find(|item| item.get("id").and_then(Value::as_str) == Some(id))
}

fn model_size(models: &[Value], id: &str, fallback: u64) -> u64 {
    model_entry(models, id)
        .and_then(|item| item.get("size").and_then(Value::as_u64))
        .unwrap_or(fallback)
}

fn model_live_state(
    store: &Store,
    models: &[Value],
    id: &str,
    fallback_size: u64,
) -> (VoiceModelState, u64, u64) {
    let entry = model_entry(models, id);
    let size = entry
        .and_then(|item| item.get("size").and_then(Value::as_u64))
        .unwrap_or(fallback_size);
    let base_done = entry
        .and_then(|item| item.get("done").and_then(Value::as_u64))
        .unwrap_or(0);
    let base_state = entry
        .and_then(|item| item.get("state").and_then(Value::as_str))
        .unwrap_or("missing");
    let prog = read_value(store, &format!("{MODEL_FAMILY}{id}"));
    let state_str = prog
        .as_ref()
        .and_then(|p| p.get("state").and_then(Value::as_str))
        .unwrap_or(base_state);
    let total = prog
        .as_ref()
        .and_then(|p| p.get("total").and_then(Value::as_u64))
        .filter(|&v| v > 0)
        .unwrap_or(size);
    let done = prog
        .as_ref()
        .and_then(|p| p.get("done").and_then(Value::as_u64))
        .unwrap_or(if state_str == "ready" {
            total
        } else {
            base_done
        })
        .min(total);
    (parse_state(state_str), done, total)
}

fn read_llm_status(store: &Store) -> VoiceLlmStatus {
    let Some(val) = read_value(store, LLM_STATUS_KEY) else {
        return VoiceLlmStatus::default();
    };
    let has_api_key = val
        .get("hasApiKey")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let llama_running = val
        .get("llamaRunning")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let llama_model = val
        .get("llamaModel")
        .and_then(Value::as_str)
        .map(str::to_owned);
    let llama_engine_available = val
        .get("llamaEngineAvailable")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let hardware = val
        .get("hardware")
        .cloned()
        .and_then(|v| serde_json::from_value::<VoiceHardwareInfo>(v).ok())
        .or_else(|| cached_hardware().cloned())
        .unwrap_or_default();
    VoiceLlmStatus {
        has_api_key,
        llama_running,
        llama_model,
        llama_engine_available,
        hardware,
    }
}

fn local_asr_bytes(models: &[Value], language: VoiceLanguage) -> u64 {
    let vad = model_size(models, "silero-vad", FALLBACK_VAD);
    match language {
        VoiceLanguage::Ru => {
            let streaming = model_size(
                models,
                "sherpa-onnx-streaming-zipformer-small-ru-vosk-int8-2025-08-16",
                28_833_045,
            );
            let accurate = model_size(
                models,
                "sherpa-onnx-nemo-transducer-giga-am-v3-russian-2025-12-16",
                229_343_109,
            );
            vad + streaming + accurate
        }
        VoiceLanguage::En => {
            let streaming = model_size(
                models,
                "sherpa-onnx-zipformer-gigaspeech-2023-12-12",
                75_220_808,
            );
            let accurate = model_size(
                models,
                "sherpa-onnx-nemo-parakeet-tdt-0.6b-v2-int8",
                661_296_952,
            );
            vad + streaming + accurate
        }
    }
    .max(match language {
        VoiceLanguage::Ru => FALLBACK_VAD + FALLBACK_ASR_RU,
        VoiceLanguage::En => FALLBACK_VAD + FALLBACK_ASR_EN,
    })
}

fn local_tts_bytes(models: &[Value], voice: &str) -> u64 {
    let id = voice_id_of(voice);
    let meta = VOICE_CATALOG.iter().find(|v| v.kind == id);
    let Some(meta) = meta else {
        return FALLBACK_QWEN_TTS;
    };
    if meta.model == VoiceModelId::Kokoro {
        return model_size(models, "kokoro-multi-lang-v1_0", FALLBACK_KOKORO);
    }
    let codec = model_size(models, "qwen-codec", 291_150_624);
    let talker = model_size(models, meta.model.as_str(), 1_182_631_008);
    let engine = models
        .iter()
        .find(|item| {
            item.get("id")
                .and_then(Value::as_str)
                .is_some_and(|s| s.starts_with("qwen-engine-"))
        })
        .and_then(|item| item.get("size").and_then(Value::as_u64))
        .unwrap_or(7_503_864);
    codec + talker + engine
}

pub(crate) fn build_mode(store: &Store) -> VoiceModeSettingsUiView {
    let cfg = read_config(store);
    let llm_status = read_llm_status(store);
    let models_list = read_value(store, MODELS_KEY)
        .and_then(|v| v.get("models").and_then(Value::as_array).cloned())
        .unwrap_or_default();
    let hw = llm_status.hardware;
    let selected_qwen = VoiceModelId::of(&cfg.custom_llm.qwen_model)
        .filter(|id| id.is_qwen_llm())
        .unwrap_or(VoiceModelId::QwenLlm4b);
    let qwen_models: Vec<VoiceQwenOptionUi> = QWEN_CATALOG
        .iter()
        .map(|spec| {
            let (state, done_bytes, size_bytes) =
                model_live_state(store, &models_list, spec.id.as_str(), spec.size_bytes);
            VoiceQwenOptionUi {
                id: spec.id,
                tier: spec.tier.to_owned(),
                params: spec.params.to_owned(),
                size_bytes,
                done_bytes,
                min_vram_bytes: spec.min_vram_bytes,
                quality: spec.quality,
                fit: fit_for(spec, &hw),
                recommended: spec.id == hw.recommended_qwen,
                selected: spec.id == selected_qwen,
                state,
            }
        })
        .collect();

    let asr = local_asr_bytes(&models_list, cfg.language);
    let tts = local_tts_bytes(&models_list, &cfg.speak.voice);
    let selected_qwen_bytes = qwen_models
        .iter()
        .find(|q| q.id == selected_qwen)
        .map(|q| q.size_bytes)
        .unwrap_or(2_740_937_888);
    let custom_bytes = asr
        + tts
        + match cfg.custom_llm.source {
            VoiceLlmSource::LocalQwen => selected_qwen_bytes,
            VoiceLlmSource::Endpoint => 0,
        };

    let options = vec![
        VoiceModeOptionUi {
            mode: VoiceMode::Server,
            selected: cfg.mode == VoiceMode::Server,
            disk_bytes: 0,
            stt_local: false,
            llm_source: "server".to_owned(),
            tts_local: false,
        },
        VoiceModeOptionUi {
            mode: VoiceMode::Hybrid,
            selected: cfg.mode == VoiceMode::Hybrid,
            disk_bytes: asr,
            stt_local: true,
            llm_source: "server".to_owned(),
            tts_local: false,
        },
        VoiceModeOptionUi {
            mode: VoiceMode::Pc,
            selected: cfg.mode == VoiceMode::Pc,
            disk_bytes: asr + tts,
            stt_local: true,
            llm_source: if cfg.llm {
                "server".to_owned()
            } else {
                "offline".to_owned()
            },
            tts_local: true,
        },
        VoiceModeOptionUi {
            mode: VoiceMode::Custom,
            selected: cfg.mode == VoiceMode::Custom,
            disk_bytes: custom_bytes,
            stt_local: true,
            llm_source: match cfg.custom_llm.source {
                VoiceLlmSource::LocalQwen => "local_qwen".to_owned(),
                VoiceLlmSource::Endpoint => "endpoint".to_owned(),
            },
            tts_local: true,
        },
    ];

    let ep = &cfg.custom_llm.endpoint;
    let endpoint_configured = !ep.base_url.trim().is_empty() && !ep.model.trim().is_empty();

    VoiceModeSettingsUiView {
        mode: cfg.mode,
        options,
        pc_llm_enabled: cfg.llm,
        custom_source: cfg.custom_llm.source,
        selected_qwen,
        qwen_models,
        hardware: hw,
        llama_running: llm_status.llama_running,
        llama_model: llm_status.llama_model,
        llama_engine_available: llm_status.llama_engine_available,
        endpoint_compat: ep.compat,
        endpoint_base_url: ep.base_url.clone(),
        endpoint_model: ep.model.clone(),
        has_api_key: llm_status.has_api_key,
        endpoint_configured,
        language: cfg.language,
    }
}
