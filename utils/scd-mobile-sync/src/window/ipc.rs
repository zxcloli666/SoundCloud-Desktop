use std::sync::{Arc, Mutex};

use serde::Deserialize;
use serde_json::{Map, Value};
use wry::PageLoadEvent;

use super::cookies::parse_allowed_cookie;
use super::port::WindowShared;
use crate::guard::{self, FetchResponse};
use crate::rules::{LoadEventKind, WindowEvent};

#[derive(Deserialize)]
struct IpcMessage {
    kind: String,
    #[serde(default)]
    id: u64,
    #[serde(default)]
    status: u16,
    #[serde(default)]
    headers: Vec<(String, String)>,
    #[serde(default)]
    body: String,
    #[serde(default)]
    error: Option<String>,
    #[serde(default)]
    detail: Option<String>,
    #[serde(default)]
    origin: Option<String>,
    #[serde(default)]
    payload: Option<Map<String, Value>>,
}

fn is_internal_about_url(raw: &str) -> bool {
    raw == "about:blank" || raw == "about:srcdoc"
}

pub(super) fn handle_navigation(shared: &Arc<Mutex<WindowShared>>, raw: &str) -> bool {
    let Ok(mut state) = shared.lock() else {
        return false;
    };
    if is_internal_about_url(raw) {
        state.emit_trace(&format!("nav allow {raw}"));
        return true;
    }
    if !guard::page_on(raw, &state.page_hosts) {
        state.emit_trace(&format!("nav BLOCKED {raw}"));
        tracing::warn!(url = raw, "mobile sync navigation blocked by page_hosts");
        return false;
    }
    state.emit_trace(&format!("nav allow {raw}"));
    state.current_url = Some(raw.to_owned());
    if let Some(event) = state.close_on.check_navigation(raw) {
        state.deliver_event(event);
    }
    true
}

pub(super) fn handle_page_load(
    shared: &Arc<Mutex<WindowShared>>,
    event: PageLoadEvent,
    loaded_url: String,
) {
    let Ok(mut state) = shared.lock() else {
        return;
    };
    let kind = match event {
        PageLoadEvent::Started => LoadEventKind::Started,
        PageLoadEvent::Finished => LoadEventKind::Finished,
    };
    state.emit_trace(&format!("load {kind:?} {loaded_url}"));
    if is_internal_about_url(&loaded_url) {
        return;
    }
    state.current_url = Some(loaded_url.clone());
    state.last_load = Some((kind, loaded_url.clone()));
    if let Some(matched) = state.close_on.check_load(kind, &loaded_url) {
        state.deliver_event(matched);
    }
}

pub(super) fn handle_ipc(shared: &Arc<Mutex<WindowShared>>, raw: &str) {
    let Ok(msg) = serde_json::from_str::<IpcMessage>(raw) else {
        return;
    };
    if msg.kind == "page_event" {
        if let Ok(state) = shared.lock()
            && let Some(detail) = msg.detail.as_deref()
        {
            state.emit_trace(&format!("page_event {detail}"));
        }
        return;
    }
    if msg.kind == "post_message" {
        let origin = msg.origin.as_deref().unwrap_or("");
        let Some(payload) = msg.payload.as_ref() else {
            return;
        };
        let Ok(mut state) = shared.lock() else {
            return;
        };
        let mut keys: Vec<&str> = payload.keys().map(String::as_str).collect();
        keys.sort_unstable();
        state.emit_trace(&format!(
            "ipc post_message origin={origin} keys={}",
            keys.join(",")
        ));
        let Some(rule) = state.close_on.post_message.clone() else {
            return;
        };
        if !rule.matches(origin, payload, &state.page_hosts) {
            return;
        }
        if let Some(cookie_field) = rule.apply_cookie_field.as_deref() {
            let Some(raw_cookie) = payload.get(cookie_field).and_then(Value::as_str) else {
                return;
            };
            match parse_allowed_cookie(
                raw_cookie,
                rule.cookie_domain.as_deref(),
                &state.allowed_hosts,
            ) {
                Ok(cookie) => {
                    state.emit_trace(&format!(
                        "ipc post_message matched; queued cookie name={} domain={}",
                        cookie.name(),
                        cookie.domain().unwrap_or("")
                    ));
                    state.pending_cookies.push(cookie);
                }
                Err(reason) => {
                    state.emit_trace(&format!("ipc post_message cookie skipped: {reason}"));
                    return;
                }
            }
        } else {
            state.emit_trace("ipc post_message matched");
        }
        let url = state.current_url.clone();
        state.deliver_event(WindowEvent::new("post_message", url));
        return;
    }
    if msg.kind != "fetch_result" {
        return;
    }
    if let Ok(mut state) = shared.lock() {
        state.emit_trace(&format!(
            "ipc fetch_result id={} status={} err={:?}",
            msg.id, msg.status, msg.error
        ));
        if let Some(tx) = state.fetches.remove(&msg.id) {
            let _ = tx.send(FetchResponse {
                status: msg.status,
                headers: guard::strip_sensitive_response_headers(msg.headers),
                body: msg.body,
                error: msg.error,
            });
        }
    }
}
