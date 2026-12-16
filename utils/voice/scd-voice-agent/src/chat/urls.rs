use serde_json::Value;

use super::stream::Refused;
use crate::types::VoiceEndpointCompat;

pub(super) const ANTHROPIC_VERSION: &str = "2023-06-01";

pub(super) fn extract_error(status: u16, body: &str) -> String {
    if let Ok(val) = serde_json::from_str::<Value>(body)
        && let Some(msg) = val
            .pointer("/error/message")
            .or_else(|| val.get("message"))
            .and_then(Value::as_str)
        && !msg.is_empty()
    {
        return format!("HTTP {status}: {msg}");
    }
    format!("HTTP {status}")
}

pub(super) fn map_status(status: u16) -> Refused {
    match status {
        401 | 403 => Refused::new("unauthorized"),
        429 => Refused::new("rate_limited"),
        400..=499 => Refused::new("bad_request"),
        500..=599 => Refused::new("unavailable"),
        _ => Refused::NETWORK,
    }
}

fn is_bare_origin(trimmed: &str) -> bool {
    let rest = trimmed
        .strip_prefix("https://")
        .or_else(|| trimmed.strip_prefix("http://"))
        .unwrap_or(trimmed);
    !rest.contains('/')
}

pub fn openai_chat_url(base: &str) -> String {
    let trimmed = base.trim().trim_end_matches('/');
    if trimmed.ends_with("/chat/completions") {
        trimmed.to_owned()
    } else if is_bare_origin(trimmed) {
        format!("{trimmed}/v1/chat/completions")
    } else {
        format!("{trimmed}/chat/completions")
    }
}

pub fn anthropic_messages_url(base: &str) -> String {
    let trimmed = base.trim().trim_end_matches('/');
    if trimmed.ends_with("/messages") {
        trimmed.to_owned()
    } else if trimmed.ends_with("/v1") {
        format!("{trimmed}/messages")
    } else {
        format!("{trimmed}/v1/messages")
    }
}

pub fn models_url(compat: VoiceEndpointCompat, base: &str) -> String {
    let trimmed = base.trim().trim_end_matches('/');
    if trimmed.ends_with("/models") {
        return trimmed.to_owned();
    }
    let root = trimmed
        .strip_suffix("/chat/completions")
        .or_else(|| trimmed.strip_suffix("/messages"))
        .unwrap_or(trimmed);
    match compat {
        VoiceEndpointCompat::Openai => {
            if is_bare_origin(root) {
                format!("{root}/v1/models")
            } else {
                format!("{root}/models")
            }
        }
        VoiceEndpointCompat::Claude => {
            if root.ends_with("/v1") {
                format!("{root}/models")
            } else {
                format!("{root}/v1/models")
            }
        }
    }
}
