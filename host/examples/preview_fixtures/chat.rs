use std::sync::{Arc, OnceLock};
use std::time::Duration;

use sc_api::testing::{Hit, Reply};
use sc_app::App;
use sc_chat_app::{Chat, STATUS_KEY};
use scd_host::Host;
use serde_json::{Value, json};

use super::chat_data::conv_id;
use super::chat_media::sample_png_bytes;
use super::chat_origin::ChatOrigin;

struct Handle {
    origin: Arc<ChatOrigin>,
    host: Arc<Host>,
}

static HANDLE: OnceLock<Handle> = OnceLock::new();

pub async fn start_origin() -> Arc<ChatOrigin> {
    let mode = std::env::var("SCD_PREVIEW_CHAT")
        .unwrap_or_default()
        .trim()
        .to_owned();
    Arc::new(ChatOrigin::start(mode).await)
}

pub fn push_room_system(sender: &str, body_json: Value) {
    if let Some(h) = HANDLE.get() {
        h.origin.push_room_system(sender, body_json);
    }
}

pub fn bind(origin: Arc<ChatOrigin>, host: Arc<Host>) {
    let chat = host.app().state::<Chat>().clone();
    origin.bind_chat(chat);
    let _ = HANDLE.set(Handle { origin, host });
}

pub async fn seed_mode(app: &App) {
    let mode = std::env::var("SCD_PREVIEW_CHAT")
        .unwrap_or_default()
        .trim()
        .to_owned();
    if mode == "relogin" || mode == "limit" {
        for _ in 0..40 {
            let phase = app
                .store()
                .get(STATUS_KEY)
                .and_then(|s| s.value["phase"].as_str().map(str::to_owned));
            if matches!(phase.as_deref(), Some("unbound" | "bound_other" | "off")) {
                break;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        return;
    }
    for _ in 0..80 {
        let ready = app
            .store()
            .get(STATUS_KEY)
            .is_some_and(|s| s.value["phase"] == "ready");
        if ready {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    let _ = app.dispatch("chat.devices_refresh", Value::Null).await;
    if mode != "alert" {
        let _ = app
            .dispatch(
                "chat.device_alerts_seen",
                json!({ "id": "00000000-0000-0000-0000-000000000020", "later": false }),
            )
            .await;
    }
    let _ = app.dispatch("chat.settings_get", Value::Null).await;
    if mode == "requests" {
        let _ = app
            .dispatch("chat.list_filter", json!({ "filter": "requests" }))
            .await;
    } else if mode == "alert"
        && let Some(h) = HANDLE.get()
    {
        h.origin.push_device_alert();
    }
}

pub fn answer_chat(hit: &Hit) -> Option<Reply> {
    let (path, qs) = hit.path.split_once('?').unwrap_or((&hit.path, ""));
    let rest = path.strip_prefix("/__preview/chat/")?;
    let Some(handle) = HANDLE.get() else {
        return Some(Reply::json(503, r#"{"ok":false}"#));
    };
    match rest {
        "bg_msg" => {
            let mut idx = None;
            let mut text = "New background mix update".to_owned();
            for pair in qs.split('&') {
                if let Some(v) = pair.strip_prefix("idx=") {
                    idx = v.parse::<usize>().ok();
                } else if let Some(v) = pair.strip_prefix("text=") {
                    text = v.replace("%20", " ");
                }
            }
            let (conv, seq) = handle.origin.push_bg_message(idx, &text);
            Some(Reply::json(
                200,
                &json!({ "ok": true, "conv": conv, "seq": seq }).to_string(),
            ))
        }
        "typing" => {
            let conv = handle.origin.push_typing();
            Some(Reply::json(
                200,
                &json!({ "ok": true, "conv": conv }).to_string(),
            ))
        }
        "open_msg" => {
            let mut idx = 1usize;
            let mut text = "Fresh live message".to_owned();
            for pair in qs.split('&') {
                if let Some(v) = pair.strip_prefix("idx=") {
                    if let Ok(n) = v.parse::<usize>() {
                        idx = n;
                    }
                } else if let Some(v) = pair.strip_prefix("text=") {
                    text = v.replace("%20", " ");
                }
            }
            let (conv, seq) = handle.origin.push_bg_message(Some(idx), &text);
            Some(Reply::json(
                200,
                &json!({ "ok": true, "conv": conv, "seq": seq }).to_string(),
            ))
        }
        "device_alert" => {
            handle.origin.push_device_alert();
            Some(Reply::json(200, r#"{"ok":true}"#))
        }
        "hidden" => {
            let visible = qs != "v=0";
            handle.host.set_surface("main", visible);
            Some(Reply::json(
                200,
                &json!({ "ok": true, "visible": visible }).to_string(),
            ))
        }
        "upload_mode" => {
            for pair in qs.split('&') {
                if let Some(v) = pair.strip_prefix("hold=") {
                    handle.origin.set_upload_hold(v == "1");
                } else if let Some(v) = pair.strip_prefix("slow=") {
                    let ms = v.parse::<u64>().unwrap_or(0);
                    handle.origin.set_upload_slow_ms(ms);
                }
            }
            Some(Reply::json(
                200,
                &json!({ "ok": true, "uploaded": handle.origin.uploaded_count() }).to_string(),
            ))
        }
        "attach_sample" => {
            let mut idx = 1usize;
            let mut art = 0usize;
            for pair in qs.split('&') {
                if let Some(v) = pair.strip_prefix("idx=") {
                    idx = v.parse().unwrap_or(1);
                } else if let Some(v) = pair.strip_prefix("art=") {
                    art = v.parse().unwrap_or(0);
                }
            }
            let conv = conv_id(idx);
            let app = handle.host.app().clone();
            let bytes = sample_png_bytes(art);
            handle.host.app().runtime().spawn(async move {
                let raw = sc_rpc::Raw {
                    body: bytes::Bytes::from(bytes),
                    headers: vec![
                        ("x-chat-conv".into(), conv.to_string()),
                        ("x-chat-name".into(), format!("studio-{art}.png")),
                    ],
                };
                let _ = app.dispatch_bytes("chat.attach_data", raw).await;
            });
            Some(Reply::json(
                200,
                &json!({ "ok": true, "conv": conv }).to_string(),
            ))
        }
        "drop_sample" => {
            let mut art = 1usize;
            for pair in qs.split('&') {
                if let Some(v) = pair.strip_prefix("art=") {
                    art = v.parse().unwrap_or(1);
                }
            }
            let path = std::env::temp_dir().join(format!("sc-drop-sample-{art}.png"));
            let _ = std::fs::write(&path, sample_png_bytes(art));
            handle.host.drag_enter(std::slice::from_ref(&path));
            if qs.contains("release=1") {
                handle.host.drop_paths(vec![path]);
            }
            Some(Reply::json(200, r#"{"ok":true}"#))
        }
        _ => Some(Reply::json(404, r#"{"ok":false}"#)),
    }
}
