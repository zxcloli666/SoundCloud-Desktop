use std::sync::OnceLock;
use std::time::Duration;

use sc_api::testing::{Hit, Reply};
use sc_app::App;
use scd_voice_agent::{
    Slices, VoiceAccess, VoiceChatPhase, VoiceHeard, VoiceIsland, VoiceIslandView, VoiceLevel,
    VoiceMic, VoicePhase, VoiceReply, VoiceSource, VoiceState,
};
use serde_json::json;

use super::voice_settings::{
    append_history, apply_settings_mode, set_preview, spawn_meter_ticks, step_model_tick,
};
use super::voice_states::apply_mode;

static APP: OnceLock<App> = OnceLock::new();

pub fn bind_app(app: App) {
    let _ = APP.set(app);
}

pub fn seed_base(app: &App) {
    let slices = app.state::<Slices>();
    slices.access.put(VoiceAccess {
        star: true,
        mic: VoiceMic::Granted,
        models_ready: true,
        needed: Vec::new(),
    });
}

pub fn apply_state(app: &App, mode: &str) {
    seed_base(app);
    if let Some(level_input) = apply_mode(app, mode) {
        spawn_levels(app.clone(), level_input, 18);
    }
}

fn spawn_levels(app: App, input: &'static str, count: usize) {
    let slices = app.state::<Slices>().clone();
    let rt = app.runtime().clone();
    rt.spawn(async move {
        for i in 0..count {
            if app.drawing() {
                let rms = 0.12 + ((i * 7 % 10) as f32) * 0.065;
                slices.level.emit(&VoiceLevel {
                    input: input.to_owned(),
                    rms,
                });
            }
            tokio::time::sleep(Duration::from_millis(33)).await;
        }
    });
}

fn spawn_stream(app: App) {
    let slices = app.state::<Slices>().clone();
    app.runtime().spawn(async move {
        slices.state.put(VoiceState {
            phase: VoicePhase::Speaking,
            source: Some(VoiceSource::Hotkey),
            input: None,
            follow: false,
            talking: true,
            error: None,
        });
        slices.island.set(VoiceIsland {
            view: VoiceIslandView::Chat {
                id: "stream-1".into(),
                heard: "tell me about this track".into(),
                phase: VoiceChatPhase::Live,
                undo: None,
                voice_lost: false,
                chars: 0,
            },
            hide_at: None,
            held: false,
        });
        let parts = [
            "Nightcall ",
            "is a 2010 ",
            "synthwave classic ",
            "by Kavinsky, ",
            "co-produced ",
            "with Guy-Manuel ",
            "from Daft Punk.",
        ];
        let mut text = String::new();
        for part in parts {
            text.push_str(part);
            slices.reply.put(VoiceReply {
                id: "stream-1".into(),
                text: text.clone(),
                marks: Vec::new(),
                done: false,
                failed: None,
            });
            tokio::time::sleep(Duration::from_millis(60)).await;
        }
        slices.reply.put(VoiceReply {
            id: "stream-1".into(),
            text: text.clone(),
            marks: Vec::new(),
            done: true,
            failed: None,
        });
        slices.island.set(VoiceIsland {
            view: VoiceIslandView::Chat {
                id: "stream-1".into(),
                heard: "tell me about this track".into(),
                phase: VoiceChatPhase::Done,
                undo: None,
                voice_lost: false,
                chars: text.chars().count() as u32,
            },
            hide_at: None,
            held: false,
        });
    });
}

pub fn answer_voice(hit: &Hit) -> Option<Reply> {
    let (path, qs) = hit.path.split_once('?').unwrap_or((&hit.path, ""));
    let rest = path.strip_prefix("/__preview/voice/")?;
    let Some(app) = APP.get() else {
        return Some(Reply::json(503, r#"{"ok":false}"#));
    };
    match rest {
        "ticks" => {
            spawn_levels(app.clone(), "mic-default", 30);
            Some(Reply::json(200, r#"{"ok":true}"#))
        }
        "meter_ticks" => {
            let secs = qs
                .strip_prefix("secs=")
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or(10);
            spawn_meter_ticks(app.clone(), secs);
            Some(Reply::json(200, r#"{"ok":true}"#))
        }
        "model_tick" => {
            step_model_tick(app);
            Some(Reply::json(200, r#"{"ok":true}"#))
        }
        "preview_on" => {
            let voice = qs
                .strip_prefix("voice=")
                .filter(|s| !s.is_empty())
                .unwrap_or("loli");
            set_preview(app, Some(voice.to_owned()));
            Some(Reply::json(200, r#"{"ok":true}"#))
        }
        "preview_off" => {
            set_preview(app, None);
            Some(Reply::json(200, r#"{"ok":true}"#))
        }
        "history_append" => {
            append_history(app);
            Some(Reply::json(200, r#"{"ok":true}"#))
        }
        "stream" => {
            spawn_stream(app.clone());
            Some(Reply::json(200, r#"{"ok":true}"#))
        }
        "undo_clear" => {
            app.state::<Slices>().undo.put(None);
            Some(Reply::json(200, r#"{"ok":true}"#))
        }
        "partial" => {
            let text = qs
                .strip_prefix("text=")
                .unwrap_or("play kavinsky")
                .replace("%20", " ");
            app.state::<Slices>().heard.put(VoiceHeard {
                partial: text,
                final_text: String::new(),
            });
            Some(Reply::json(200, r#"{"ok":true}"#))
        }
        mode => {
            if !apply_settings_mode(app, mode) {
                apply_state(app, mode);
            }
            Some(Reply::json(
                200,
                &json!({ "ok": true, "mode": mode }).to_string(),
            ))
        }
    }
}
