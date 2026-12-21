use sc_app::Store;
use scd_voice_agent::chat::failure_of;
use scd_voice_agent::{
    ACCESS_KEY, HEARD_KEY, MODEL_FAMILY, MODELS_KEY, REPLY_KEY, VoiceHeard, VoiceModelId,
    VoiceToolMark,
};
use serde_json::Value;

use super::types::{VoiceDownloadSummary, VoiceReplyUiView, VoiceToolMarkView, VoiceToolName};

#[derive(Default)]
pub(crate) struct ReplyTracker {
    id: String,
    text: String,
    chunks: Vec<String>,
}

impl ReplyTracker {
    pub(crate) fn update(&mut self, id: &str, text: &str, done: bool) -> Vec<String> {
        if id != self.id {
            self.id = id.to_owned();
            self.text.clear();
            self.chunks.clear();
        }
        if done {
            self.text = text.to_owned();
            self.chunks.clear();
            return Vec::new();
        }
        if let Some(delta) = text.strip_prefix(&self.text) {
            if !delta.is_empty() {
                self.chunks.push(delta.to_owned());
                self.text = text.to_owned();
            }
        } else {
            self.chunks.clear();
            if !text.is_empty() {
                self.chunks.push(text.to_owned());
            }
            self.text = text.to_owned();
        }
        self.chunks.clone()
    }
}

pub(crate) fn read_value(store: &Store, key: &str) -> Option<Value> {
    store.get(key).map(|slice| (*slice.value).clone())
}

pub(crate) fn build_download(store: &Store) -> Option<VoiceDownloadSummary> {
    let models = read_value(store, MODELS_KEY)?;
    let list = models.get("models")?.as_array()?;
    let mut downloading = false;
    let mut done = 0u64;
    let mut total = 0u64;
    for item in list {
        let state = item
            .get("state")
            .and_then(Value::as_str)
            .unwrap_or("missing");
        let id = item.get("id").and_then(Value::as_str).unwrap_or("");
        let size = item.get("size").and_then(Value::as_u64).unwrap_or(0);
        let prog = read_value(store, &format!("{MODEL_FAMILY}{id}"));
        let prog_state = prog
            .as_ref()
            .and_then(|p| p.get("state").and_then(Value::as_str));
        if state != "downloading" && prog_state != Some("downloading") {
            continue;
        }
        downloading = true;
        let item_total = prog
            .as_ref()
            .and_then(|p| p.get("total").and_then(Value::as_u64))
            .filter(|&v| v > 0)
            .unwrap_or(size);
        let item_done = prog
            .as_ref()
            .and_then(|p| p.get("done").and_then(Value::as_u64))
            .unwrap_or(0)
            .min(item_total);
        done = done.saturating_add(item_done);
        total = total.saturating_add(item_total);
    }
    if !downloading {
        return None;
    }
    let percent = done
        .saturating_mul(100)
        .checked_div(total)
        .unwrap_or(0)
        .min(100) as u8;
    Some(VoiceDownloadSummary {
        done,
        total,
        percent,
    })
}

pub(crate) fn build_heard(store: &Store) -> VoiceHeard {
    let Some(val) = read_value(store, HEARD_KEY) else {
        return VoiceHeard::default();
    };
    VoiceHeard {
        partial: val
            .get("partial")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
        final_text: val
            .get("final")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
    }
}

pub(crate) fn build_reply(store: &Store, tracker: &mut ReplyTracker) -> VoiceReplyUiView {
    let Some(val) = read_value(store, REPLY_KEY) else {
        tracker.update("", "", true);
        return VoiceReplyUiView::default();
    };
    let id = val
        .get("id")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let text = val
        .get("text")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let done = val.get("done").and_then(Value::as_bool).unwrap_or(false);
    let marks = val
        .get("marks")
        .cloned()
        .and_then(|m| serde_json::from_value::<Vec<VoiceToolMark>>(m).ok())
        .unwrap_or_default()
        .into_iter()
        .map(to_mark_view)
        .collect();
    let failure = val.get("failed").and_then(Value::as_str).map(failure_of);
    let chunks = tracker.update(&id, &text, done);
    VoiceReplyUiView {
        id,
        chunks,
        text,
        marks,
        done,
        failure,
    }
}

pub(crate) fn to_mark_view(mark: VoiceToolMark) -> VoiceToolMarkView {
    let tool = serde_json::from_value::<VoiceToolName>(Value::String(mark.tool.clone())).ok();
    VoiceToolMarkView {
        tool,
        raw_tool: mark.tool,
        ok: mark.ok,
        intent: mark.intent,
        kind: mark.kind,
        text: mark.text,
    }
}

pub(crate) fn missing_needed_models(store: &Store) -> Vec<VoiceModelId> {
    let Some(models) = read_value(store, MODELS_KEY) else {
        return Vec::new();
    };
    let Some(list) = models.get("models").and_then(Value::as_array) else {
        return Vec::new();
    };
    list.iter()
        .filter(|item| {
            let needed = item.get("needed").and_then(Value::as_bool).unwrap_or(false);
            let state = item
                .get("state")
                .and_then(Value::as_str)
                .unwrap_or("missing");
            needed && matches!(state, "missing" | "partial" | "corrupt")
        })
        .filter_map(|item| item.get("id").cloned())
        .filter_map(|id| serde_json::from_value::<VoiceModelId>(id).ok())
        .collect()
}

pub(crate) fn is_model_ready(store: &Store) -> bool {
    let Some(access) = read_value(store, ACCESS_KEY) else {
        return true;
    };
    let has_models = read_value(store, MODELS_KEY)
        .and_then(|v| {
            v.get("models")
                .and_then(Value::as_array)
                .map(|a| !a.is_empty())
        })
        .unwrap_or(false);
    if !has_models {
        return true;
    }
    access
        .get("models_ready")
        .and_then(Value::as_bool)
        .unwrap_or(true)
}
