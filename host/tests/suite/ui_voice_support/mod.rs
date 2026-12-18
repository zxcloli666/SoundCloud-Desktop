use std::time::Duration;

use sc_app::{App, Change};
use scd_voice_agent::{
    AppBridge, CommandEvent, EngineSource, Registry, Stack, ToolEnv, TurnCache, UI_EVENT,
    VoiceDomScreen, VoiceHandle, VoiceIsland, VoiceIslandView, VoiceLanguage, VoiceUiAnswer,
    VoiceUiRequest,
};
use serde_json::{Value, json};

pub async fn settle() {
    tokio::time::sleep(Duration::from_millis(40)).await;
}

pub async fn wait_slice_eq(app: &App, key: &str, path: &[&str], expected: Value) {
    let store = app.store();
    let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
    loop {
        let actual = store.get(key).map(|entry| {
            let mut v: &Value = &entry.value;
            for seg in path {
                v = &v[*seg];
            }
            v.clone()
        });
        if actual.as_ref() == Some(&expected) {
            return;
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "slice {key} at {path:?} stayed {actual:?}, expected {expected:?}"
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

pub fn island(view: VoiceIslandView) -> VoiceIsland {
    VoiceIsland {
        view,
        hide_at: None,
        held: false,
    }
}

pub fn collect_voice_slices(bus: &mut tokio::sync::broadcast::Receiver<Change>) -> Vec<String> {
    use tokio::sync::broadcast::error::TryRecvError;
    let mut out = Vec::new();
    loop {
        match bus.try_recv() {
            Ok(Change::Slice(changed)) if changed.key.starts_with("ui.voice_") => {
                out.push(changed.key.to_string());
            }
            Ok(_) | Err(TryRecvError::Lagged(_)) => {}
            Err(_) => return out,
        }
    }
}

pub async fn wait_voice_slices(
    bus: &mut tokio::sync::broadcast::Receiver<Change>,
    wanted: &[&str],
) -> Vec<String> {
    let mut out = Vec::new();
    let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
    while tokio::time::Instant::now() < deadline
        && !wanted.iter().all(|key| out.iter().any(|seen| seen == key))
    {
        settle().await;
        out.extend(collect_voice_slices(bus));
    }
    settle().await;
    out.extend(collect_voice_slices(bus));
    out
}

pub async fn run_screen_tool(app: App, title: &str) -> Value {
    let mut events = app.store().bus().subscribe_events();
    let (answer_app, title) = (app.clone(), title.to_owned());
    let responder = tokio::spawn(async move {
        while let Ok(event) = events.recv().await {
            if event.name.as_ref() != UI_EVENT {
                continue;
            }
            let req: VoiceUiRequest = serde_json::from_value((*event.payload).clone()).unwrap();
            let screen = VoiceDomScreen {
                title,
                ..VoiceDomScreen::default()
            };
            let answer = VoiceUiAnswer::Screen { screen };
            answer_app
                .dispatch("voice.ui_answer", json!({ "id": req.id, "answer": answer }))
                .await
                .unwrap();
            break;
        }
    });
    let ran = tokio::task::spawn_blocking(move || {
        let port = AppBridge::from_app(app.clone(), None, None);
        let notes = app.state::<VoiceHandle>().clone();
        let cmd = CommandEvent {
            id: "c-screen".into(),
            source: EngineSource::Typed,
            heard: "screen".into(),
            normalized: "screen".into(),
            intent: "none",
            kind_hint: None,
            number: None,
            decision: None,
            chatless: false,
            candidates: Vec::new(),
            group: None,
            step: None,
            steps: None,
        };
        let (mut stack, mut cache) = (Stack::default(), TurnCache::default());
        let mut env = ToolEnv {
            cmd: &cmd,
            language: VoiceLanguage::En,
            now: 0,
            stack: &mut stack,
            cache: &mut cache,
            port: &port,
            notes: &notes,
            undo: false,
            ask: false,
            talk: None,
        };
        Registry::standard()
            .run("screen", &json!({}), &mut env)
            .unwrap()
    })
    .await
    .unwrap();
    responder.await.unwrap();
    ran.result
}
