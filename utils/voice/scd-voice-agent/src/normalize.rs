use serde_json::Value;

use crate::ids::VoiceModelId;
use crate::types::{DEFAULT_QWEN_LLM, VoiceConfig, VoiceMode, default_hotkey};
use crate::voices::{DEFAULT_VOICE, has_server_voice, known_voice};

const SPEED: (f64, f64) = (0.5, 2.0);
const PITCH: (f64, f64) = (-12.0, 12.0);
const FOLLOW_MAX: f64 = 120.0;
pub const NAME_MAX: usize = 40;
pub const OWN_MAX: usize = 300;
const ENDPOINT_MAX: usize = 256;

fn one_line(text: &str, max: usize) -> String {
    let replaced: String = text
        .chars()
        .map(|ch| {
            if ch.is_control() || ch == '\u{2028}' || ch == '\u{2029}' {
                ' '
            } else {
                ch
            }
        })
        .collect();
    replaced
        .trim()
        .chars()
        .take(max)
        .collect::<String>()
        .trim()
        .to_owned()
}

pub fn normalize(config: &mut VoiceConfig) {
    config.activation.wake.sensitivity = config.activation.wake.sensitivity.clamp(0.0, 1.0);
    config.duck = config.duck.clamp(0.0, 1.0);
    config.speak.speed = config.speak.speed.clamp(SPEED.0, SPEED.1);
    config.speak.pitch = config.speak.pitch.clamp(PITCH.0, PITCH.1);
    config.follow.after = config.follow.after.clamp(0.0, FOLLOW_MAX);
    config.follow.talk = config.follow.talk.clamp(0.0, FOLLOW_MAX);
    config.speak.voice = known_voice(&config.speak.voice).to_owned();
    config.speak.server = matches!(config.mode, VoiceMode::Server | VoiceMode::Hybrid);
    if config.speak.server && !has_server_voice(&config.speak.voice) {
        config.speak.voice = DEFAULT_VOICE.to_owned();
    }
    if !VoiceModelId::of(&config.custom_llm.qwen_model).is_some_and(|id| id.is_qwen_llm()) {
        config.custom_llm.qwen_model = DEFAULT_QWEN_LLM.to_owned();
    }
    config.custom_llm.endpoint.base_url =
        one_line(&config.custom_llm.endpoint.base_url, ENDPOINT_MAX);
    config.custom_llm.endpoint.model = one_line(&config.custom_llm.endpoint.model, ENDPOINT_MAX);
    config.listener.name = one_line(&config.listener.name, NAME_MAX);
    config.relation.own = one_line(&config.relation.own, OWN_MAX);
    config.activation.hotkey = clean_hotkey(config.activation.hotkey.take());
}

fn clean_hotkey(hotkey: Option<String>) -> Option<String> {
    let raw = hotkey?;
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    match scd_hotkeys::validate_accelerator(trimmed) {
        Ok(canonical) => Some(canonical),
        Err(problem) => {
            tracing::warn!(%problem, "voice hotkey rejected, using the default");
            Some(default_hotkey().to_owned())
        }
    }
}

pub fn merge_saved(defaults: &VoiceConfig, saved: &Value) -> VoiceConfig {
    let mut merged = serde_json::to_value(defaults).expect("config serializes");
    let mut paths = Vec::new();
    leaves(&merged, saved, &mut Vec::new(), &mut paths);
    for (path, value) in paths {
        let slot = slot_at(&mut merged, &path);
        let previous = std::mem::replace(slot, value);
        if serde_json::from_value::<VoiceConfig>(merged.clone()).is_err() {
            tracing::warn!(field = %path.join("."), "legacy voice setting rejected");
            *slot_at(&mut merged, &path) = previous;
        }
    }
    let mut config = serde_json::from_value(merged).unwrap_or_else(|_| defaults.clone());
    if saved.get("mode").is_none() {
        config.mode = if config.speak.server {
            VoiceMode::Hybrid
        } else {
            VoiceMode::Pc
        };
    }
    normalize(&mut config);
    config
}

fn leaves(
    base: &Value,
    saved: &Value,
    path: &mut Vec<String>,
    out: &mut Vec<(Vec<String>, Value)>,
) {
    let (Some(base), Some(saved)) = (base.as_object(), saved.as_object()) else {
        return;
    };
    for (key, base_value) in base {
        let Some(saved_value) = saved.get(key) else {
            continue;
        };
        path.push(key.clone());
        if base_value.is_object() {
            leaves(base_value, saved_value, path, out);
        } else {
            out.push((path.clone(), saved_value.clone()));
        }
        path.pop();
    }
}

fn slot_at<'a>(root: &'a mut Value, path: &[String]) -> &'a mut Value {
    path.iter()
        .fold(root, |value, key| &mut value[key.as_str()])
}
