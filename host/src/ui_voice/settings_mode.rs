use sc_app::Store;
use scd_voice_agent::{
    LLM_STATUS_KEY, MODEL_FAMILY, MODELS_KEY, QWEN_CATALOG, VOICE_CATALOG, VoiceHardwareInfo,
    VoiceLanguage, VoiceLlmSource, VoiceLlmStatus, VoiceMode, VoiceModelId, VoiceModelState,
    cached_hardware, fit_for, voice_id_of,
};
use serde_json::Value;

use super::build_parts::read_value;
use super::settings_build::read_config;
pub use super::settings_mode_types::{
    UI_VOICE_MODE_KEY, VoiceEndpointSaveArgs, VoiceLlmSourceArgs, VoiceModeArgs, VoiceModeOptionUi,
    VoiceModeSettingsUiView, VoiceQwenOptionUi, VoiceSelectQwenArgs,
};

const FALLBACK_VAD: u64 = 643_854;
const FALLBACK_ASR_RU: u64 = 28_833_045 + 229_343_109;
const FALLBACK_ASR_EN: u64 = 75_220_808 + 661_296_952;
const FALLBACK_KOKORO: u64 = 353_762_203;
const FALLBACK_QWEN_TTS: u64 = 291_150_624 + 1_182_631_008 + 7_503_864;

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
    let get_bool = |key| val.get(key).and_then(Value::as_bool).unwrap_or(false);
    let hardware = val
        .get("hardware")
        .cloned()
        .and_then(|v| serde_json::from_value::<VoiceHardwareInfo>(v).ok())
        .or_else(|| cached_hardware().cloned())
        .unwrap_or_default();
    VoiceLlmStatus {
        has_api_key: get_bool("hasApiKey"),
        llama_running: get_bool("llamaRunning"),
        llama_model: val
            .get("llama_model")
            .and_then(Value::as_str)
            .map(str::to_owned),
        llama_engine_available: get_bool("llamaEngineAvailable"),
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
            (vad + streaming + accurate).max(FALLBACK_VAD + FALLBACK_ASR_RU)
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
            (vad + streaming + accurate).max(FALLBACK_VAD + FALLBACK_ASR_EN)
        }
    }
}

fn local_tts_bytes(models: &[Value], voice: &str) -> u64 {
    let id = voice_id_of(voice);
    let Some(meta) = VOICE_CATALOG.iter().find(|v| v.kind == id) else {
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

fn mode_option(
    mode: VoiceMode,
    current: VoiceMode,
    disk_bytes: u64,
    stt_local: bool,
    llm_source: &str,
    tts_local: bool,
) -> VoiceModeOptionUi {
    VoiceModeOptionUi {
        mode,
        selected: current == mode,
        disk_bytes,
        stt_local,
        llm_source: llm_source.to_owned(),
        tts_local,
    }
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
    let pc_llm = if cfg.llm { "server" } else { "offline" };
    let custom_llm = match cfg.custom_llm.source {
        VoiceLlmSource::LocalQwen => "local_qwen",
        VoiceLlmSource::Endpoint => "endpoint",
    };
    let options = vec![
        mode_option(VoiceMode::Server, cfg.mode, 0, false, "server", false),
        mode_option(VoiceMode::Hybrid, cfg.mode, asr, true, "server", false),
        mode_option(VoiceMode::Pc, cfg.mode, asr + tts, true, pc_llm, true),
        mode_option(
            VoiceMode::Custom,
            cfg.mode,
            custom_bytes,
            true,
            custom_llm,
            true,
        ),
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
