use scd_voice_agent::{VoiceChatPhase, VoiceIslandEntity, VoiceIslandItem, VoiceIslandView};
use serde_json::Value;

pub(crate) fn parse_island_view(value: &Value) -> Option<VoiceIslandView> {
    let kind = value.get("kind").and_then(Value::as_str)?;
    match kind {
        "hidden" => Some(VoiceIslandView::Hidden),
        "listening" => Some(VoiceIslandView::Listening {
            source: value
                .get("source")
                .cloned()
                .and_then(|v| serde_json::from_value(v).ok()),
        }),
        "thinking" => Some(VoiceIslandView::Thinking),
        "speaking" => Some(VoiceIslandView::Speaking),
        "asking" => Some(VoiceIslandView::Asking {
            id: value.get("id")?.as_str()?.to_owned(),
            heard: value.get("heard")?.as_str()?.to_owned(),
            first: parse_entity(value.get("first")?)?,
            second: value.get("second").and_then(parse_entity),
        }),
        "done" => Some(VoiceIslandView::Done {
            id: value.get("id")?.as_str()?.to_owned(),
            heard: value.get("heard")?.as_str()?.to_owned(),
            items: value
                .get("items")
                .and_then(Value::as_array)
                .map(|arr| arr.iter().filter_map(parse_item).collect())
                .unwrap_or_default(),
            undo: value.get("undo").and_then(Value::as_bool).unwrap_or(false),
            at: value.get("at").and_then(Value::as_i64).unwrap_or(0),
        }),
        "not_found" => Some(VoiceIslandView::NotFound {
            heard: value.get("heard")?.as_str()?.to_owned(),
        }),
        "failed" => Some(VoiceIslandView::Failed {
            display: value.get("display")?.as_str()?.to_owned(),
        }),
        "error" => Some(VoiceIslandView::Error {
            code: serde_json::from_value(value.get("code")?.clone()).ok()?,
        }),
        "chat" => Some(VoiceIslandView::Chat {
            id: value.get("id")?.as_str()?.to_owned(),
            heard: value.get("heard")?.as_str()?.to_owned(),
            phase: parse_chat_phase(value.get("phase")?.as_str()?),
            undo: value.get("undo").and_then(Value::as_str).map(str::to_owned),
            voice_lost: value
                .get("voice_lost")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            chars: value.get("chars").and_then(Value::as_u64).unwrap_or(0) as u32,
        }),
        _ => None,
    }
}

fn parse_chat_phase(raw: &str) -> VoiceChatPhase {
    match raw {
        "live" => VoiceChatPhase::Live,
        "failed" => VoiceChatPhase::Failed,
        _ => VoiceChatPhase::Done,
    }
}

fn parse_entity(value: &Value) -> Option<VoiceIslandEntity> {
    Some(VoiceIslandEntity {
        kind: serde_json::from_value(value.get("kind")?.clone()).ok()?,
        name: value.get("name")?.as_str()?.to_owned(),
        artist: value
            .get("artist")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
        id: value.get("id")?.as_str()?.to_owned(),
    })
}

fn parse_item(value: &Value) -> Option<VoiceIslandItem> {
    Some(VoiceIslandItem {
        intent: serde_json::from_value(value.get("intent")?.clone()).ok()?,
        entity: value.get("entity").and_then(parse_entity),
        display: value.get("display")?.as_str()?.to_owned(),
    })
}
