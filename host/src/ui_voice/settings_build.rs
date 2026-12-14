use sc_app::Store;
use scd_voice_agent::{
    ACCESS_KEY, CONFIG_KEY, MODEL_FAMILY, MODELS_KEY, STATE_KEY, VoiceConfig, VoiceErrorCode,
    VoiceMode, VoicePhase, voice_gender,
};
use serde_json::Value;

use super::build_parts::{is_model_ready, read_value};
use super::settings_types::{
    VoiceHeroState, VoiceHeroUiView, VoiceModelsSummaryUiView, VoiceOrbMode,
};

pub(crate) fn read_config(store: &Store) -> VoiceConfig {
    read_value(store, CONFIG_KEY)
        .and_then(|v| serde_json::from_value::<VoiceConfig>(v).ok())
        .unwrap_or_default()
}

pub(crate) fn parse_phase(value: Option<&Value>) -> VoicePhase {
    match value
        .and_then(|v| v.get("phase"))
        .and_then(Value::as_str)
        .unwrap_or("idle")
    {
        "listening" => VoicePhase::Listening,
        "thinking" => VoicePhase::Thinking,
        "asking" => VoicePhase::Asking,
        "speaking" => VoicePhase::Speaking,
        _ => VoicePhase::Idle,
    }
}

pub(crate) fn parse_error_code(value: Option<&Value>) -> Option<VoiceErrorCode> {
    value?
        .get("error")?
        .get("code")
        .and_then(Value::as_str)
        .map(VoiceErrorCode::from_engine)
}

pub(crate) fn models_listen_ready(store: &Store) -> bool {
    if read_config(store).mode == VoiceMode::Server {
        return true;
    }
    let Some(models) = read_value(store, MODELS_KEY) else {
        return true;
    };
    let Some(list) = models.get("models").and_then(Value::as_array) else {
        return true;
    };
    if list.is_empty() {
        return true;
    }
    let listen: Vec<&Value> = list
        .iter()
        .filter(|m| m.get("listen").and_then(Value::as_bool).unwrap_or(false))
        .collect();
    !listen.is_empty()
        && listen
            .iter()
            .all(|m| m.get("state").and_then(Value::as_str) == Some("ready"))
}

pub(crate) fn build_models_summary(store: &Store) -> VoiceModelsSummaryUiView {
    let Some(models) = read_value(store, MODELS_KEY) else {
        return VoiceModelsSummaryUiView::default();
    };
    let Some(list) = models.get("models").and_then(Value::as_array) else {
        return VoiceModelsSummaryUiView::default();
    };
    let mut required = 0u32;
    let mut ready = 0u32;
    let mut downloading = false;
    let mut broken = false;
    let mut active_done = 0u64;
    let mut active_total = 0u64;
    let mut missing_bytes = 0u64;
    let mut on_disk = 0u64;
    for item in list {
        let id = item.get("id").and_then(Value::as_str).unwrap_or("");
        let size = item.get("size").and_then(Value::as_u64).unwrap_or(0);
        let base_done = item.get("done").and_then(Value::as_u64).unwrap_or(0);
        let base_state = item
            .get("state")
            .and_then(Value::as_str)
            .unwrap_or("missing");
        let needed = item.get("needed").and_then(Value::as_bool).unwrap_or(false);
        let prog = read_value(store, &format!("{MODEL_FAMILY}{id}"));
        let state = prog
            .as_ref()
            .and_then(|p| p.get("state").and_then(Value::as_str))
            .unwrap_or(base_state);
        let item_total = prog
            .as_ref()
            .and_then(|p| p.get("total").and_then(Value::as_u64))
            .filter(|&v| v > 0)
            .unwrap_or(size);
        let item_done = prog
            .as_ref()
            .and_then(|p| p.get("done").and_then(Value::as_u64))
            .unwrap_or(if state == "ready" {
                item_total
            } else {
                base_done
            })
            .min(item_total);

        if state == "downloading" {
            downloading = true;
        }
        if state == "corrupt" {
            broken = true;
        }
        if matches!(state, "downloading" | "partial") {
            active_done = active_done.saturating_add(item_done);
            active_total = active_total.saturating_add(item_total);
        }
        on_disk = on_disk.saturating_add(if state == "ready" {
            item_total
        } else {
            item_done
        });
        if needed {
            required += 1;
            if state == "ready" {
                ready += 1;
            } else {
                let counted = if state == "corrupt" { 0 } else { item_done };
                missing_bytes = missing_bytes.saturating_add(item_total.saturating_sub(counted));
            }
        }
    }
    let percent = active_done
        .saturating_mul(100)
        .checked_div(active_total)
        .unwrap_or(0)
        .min(100) as u8;
    VoiceModelsSummaryUiView {
        required,
        ready,
        missing: required.saturating_sub(ready),
        downloading,
        done: active_done,
        total: active_total,
        percent,
        missing_bytes,
        on_disk,
        broken,
    }
}

pub(crate) fn build_hero(store: &Store) -> VoiceHeroUiView {
    let cfg = read_config(store);
    let star = read_value(store, ACCESS_KEY)
        .and_then(|v| v.get("star").and_then(Value::as_bool))
        .unwrap_or(false);
    let state = read_value(store, STATE_KEY);
    let phase = parse_phase(state.as_ref());
    let err = parse_error_code(state.as_ref());
    let engine_missing = err == Some(VoiceErrorCode::EngineMissing);
    let models_ready =
        cfg.mode == VoiceMode::Server || (models_listen_ready(store) && is_model_ready(store));
    let summary = build_models_summary(store);
    let can_talk = cfg.enabled && models_ready && !engine_missing;
    let orb_mode = if engine_missing {
        VoiceOrbMode::Error
    } else if !cfg.enabled || !models_ready {
        VoiceOrbMode::Off
    } else if err.is_some() && phase == VoicePhase::Idle {
        VoiceOrbMode::Error
    } else {
        match phase {
            VoicePhase::Listening => VoiceOrbMode::Listening,
            VoicePhase::Thinking | VoicePhase::Asking => VoiceOrbMode::Thinking,
            VoicePhase::Speaking => VoiceOrbMode::Speaking,
            VoicePhase::Idle => VoiceOrbMode::Idle,
        }
    };
    let hero_state = if engine_missing {
        VoiceHeroState::Missing
    } else if !cfg.enabled {
        VoiceHeroState::Off
    } else if !models_ready {
        if summary.downloading {
            VoiceHeroState::Downloading
        } else if summary.broken {
            VoiceHeroState::Broken
        } else {
            VoiceHeroState::Models
        }
    } else {
        match phase {
            VoicePhase::Listening => VoiceHeroState::Listening,
            VoicePhase::Thinking => VoiceHeroState::Thinking,
            VoicePhase::Asking => VoiceHeroState::Asking,
            VoicePhase::Speaking => VoiceHeroState::Speaking,
            VoicePhase::Idle => VoiceHeroState::Ready,
        }
    };
    let input = state
        .as_ref()
        .and_then(|v| v.get("input").and_then(Value::as_str).map(str::to_owned));
    let ep = &cfg.custom_llm.endpoint;
    let endpoint_configured = !ep.base_url.trim().is_empty() && !ep.model.trim().is_empty();
    let wake_supported = cfg.mode != VoiceMode::Server;
    let chat_enabled = cfg.mode != VoiceMode::Pc || cfg.llm;
    VoiceHeroUiView {
        star,
        enabled: cfg.enabled,
        mode: cfg.mode,
        custom_source: cfg.custom_llm.source,
        endpoint_configured,
        wake_supported,
        chat_enabled,
        language: cfg.language,
        engine_missing,
        models_ready,
        orb_mode,
        hero_state,
        can_talk,
        listening: phase == VoicePhase::Listening,
        live_speech: matches!(phase, VoicePhase::Listening | VoicePhase::Thinking),
        thinking: phase == VoicePhase::Thinking,
        voice_gender: voice_gender(&cfg.speak.voice),
        hotkey: cfg.activation.hotkey,
        hold: cfg.activation.hold,
        input,
    }
}
