mod common;

use std::time::Duration;

use sc_app::Change;
use scd_host::{
    UI_ROUTE_KEY, UI_VOICE_HEARD_KEY, UI_VOICE_ISLAND_KEY, UI_VOICE_MIC_KEY, UI_VOICE_REPLY_KEY,
};
use scd_voice_agent::{
    Slices, VoiceAccess, VoiceChatPhase, VoiceHeard, VoiceIsland, VoiceIslandView, VoiceMic,
    VoiceModelId, VoiceModelInfo, VoiceModelProgress, VoiceModelState, VoiceModels, VoicePhase,
    VoiceReply, VoiceSource, VoiceState,
};
use serde_json::{Value, json};

async fn settle() {
    tokio::time::sleep(Duration::from_millis(40)).await;
}

#[tokio::test]
async fn ui_voice_hidden_publishes_zero_slices_and_rebuilds_once_on_show() {
    let fixture = common::start().await;
    let app = fixture.host.app();
    let store = app.store();
    let slices = app.state::<Slices>();

    fixture.host.set_surface("main", false);
    settle().await;
    let mut bus = store.bus().subscribe();

    slices.access.put(VoiceAccess {
        star: true,
        mic: VoiceMic::Granted,
        models_ready: true,
        needed: Vec::new(),
    });
    slices.state.put(VoiceState {
        phase: VoicePhase::Listening,
        source: Some(VoiceSource::Hotkey),
        input: Some("mic-1".into()),
        follow: false,
        talking: false,
        error: None,
    });
    slices.island.set(VoiceIsland {
        view: VoiceIslandView::Listening {
            source: Some(VoiceSource::Hotkey),
        },
        hide_at: None,
        held: false,
    });
    slices.heard.put(VoiceHeard {
        partial: "play jazz".into(),
        final_text: String::new(),
    });
    slices.reply.put(VoiceReply {
        id: "r1".into(),
        text: "Sure".into(),
        marks: Vec::new(),
        done: false,
        failed: None,
    });
    settle().await;

    let mut hidden_publishes = Vec::new();
    while let Ok(msg) = bus.try_recv() {
        if let Change::Slice(changed) = msg
            && changed.key.starts_with("ui.voice_")
        {
            hidden_publishes.push(changed.key.to_string());
        }
    }
    assert!(
        hidden_publishes.is_empty(),
        "expected 0 ui.voice_* publishes while hidden, got {hidden_publishes:?}"
    );

    fixture.host.set_surface("main", true);
    settle().await;

    let mut show_publishes = Vec::new();
    while let Ok(msg) = bus.try_recv() {
        if let Change::Slice(changed) = msg
            && changed.key.starts_with("ui.voice_")
        {
            show_publishes.push(changed.key.to_string());
        }
    }
    assert!(show_publishes.contains(&UI_VOICE_ISLAND_KEY.to_owned()));
    assert!(show_publishes.contains(&UI_VOICE_HEARD_KEY.to_owned()));
    assert!(show_publishes.contains(&UI_VOICE_REPLY_KEY.to_owned()));
    let island_count = show_publishes
        .iter()
        .filter(|k| k.as_str() == UI_VOICE_ISLAND_KEY)
        .count();
    assert_eq!(
        island_count, 1,
        "expected 1 publish on show, got {island_count}"
    );

    let island = store.get(UI_VOICE_ISLAND_KEY).unwrap().value;
    assert_eq!(island["shown"], true);
    assert_eq!(island["view"]["kind"], "listening");
    let heard = store.get(UI_VOICE_HEARD_KEY).unwrap().value;
    assert_eq!(heard["partial"], "play jazz");
    let reply = store.get(UI_VOICE_REPLY_KEY).unwrap().value;
    assert_eq!(reply["chunks"], json!(["Sure"]));

    slices.heard.put(VoiceHeard {
        partial: "play jazz".into(),
        final_text: String::new(),
    });
    settle().await;
    let mut dup_publishes = 0;
    while let Ok(msg) = bus.try_recv() {
        if let Change::Slice(changed) = msg
            && changed.key.as_ref() == UI_VOICE_HEARD_KEY
        {
            dup_publishes += 1;
        }
    }
    assert_eq!(dup_publishes, 0, "equal heard value should not republish");
}

#[tokio::test]
async fn ui_voice_projects_download_failure_undo_and_route() {
    let fixture = common::start().await;
    let app = fixture.host.app();
    let store = app.store();
    let slices = app.state::<Slices>();
    fixture.host.set_surface("main", true);
    settle().await;

    let route = app
        .dispatch(
            "ui.set_route",
            json!({ "pathname": "/home", "settingsSection": null }),
        )
        .await
        .unwrap();
    assert_eq!(route["page"], "home");
    assert_eq!(store.get(UI_ROUTE_KEY).unwrap().value["page"], "home");

    slices.models.put(VoiceModels {
        models: vec![VoiceModelInfo {
            id: VoiceModelId::QwenLoli,
            kind: "tts".into(),
            language: "ru".into(),
            size: 1000,
            state: VoiceModelState::Downloading,
            license: "Apache-2.0".into(),
            needed: true,
            listen: false,
        }],
    });
    slices.progress.set(
        "qwen-loli",
        VoiceModelProgress {
            state: VoiceModelState::Downloading,
            done: 400,
            total: 1000,
        },
    );
    settle().await;

    let island = store.get(UI_VOICE_ISLAND_KEY).unwrap().value;
    assert_eq!(island["shown"], true);
    assert_eq!(island["download"]["percent"], 40);

    app.dispatch(
        "ui.set_route",
        json!({ "pathname": "/settings", "settingsSection": "voice" }),
    )
    .await
    .unwrap();
    settle().await;
    let island = store.get(UI_VOICE_ISLAND_KEY).unwrap().value;
    assert_eq!(island["shown"], false);
    assert!(island["download"].is_null());

    slices.island.set(VoiceIsland {
        view: VoiceIslandView::Chat {
            id: "c1".into(),
            heard: "what is this".into(),
            phase: VoiceChatPhase::Failed,
            undo: None,
            voice_lost: false,
            chars: 0,
        },
        hide_at: None,
        held: false,
    });
    slices.reply.put(VoiceReply {
        id: "c1".into(),
        text: String::new(),
        marks: Vec::new(),
        done: true,
        failed: Some("rate_limited".into()),
    });
    settle().await;
    let island = store.get(UI_VOICE_ISLAND_KEY).unwrap().value;
    assert_eq!(island["chatFailure"], "busy");
    let reply = store.get(UI_VOICE_REPLY_KEY).unwrap().value;
    assert_eq!(reply["failure"], "busy");

    slices.island.set(VoiceIsland {
        view: VoiceIslandView::Error {
            code: "no_models".into(),
        },
        hide_at: None,
        held: false,
    });
    settle().await;
    let island = store.get(UI_VOICE_ISLAND_KEY).unwrap().value;
    assert_eq!(island["fix"], "download");

    slices.access.put(VoiceAccess {
        star: true,
        mic: VoiceMic::Granted,
        models_ready: true,
        needed: Vec::new(),
    });
    let _ = app
        .dispatch("voice.patch", json!({ "enabled": true }))
        .await
        .unwrap();
    settle().await;
    let mic = store.get(UI_VOICE_MIC_KEY).unwrap().value;
    assert_eq!(mic["visible"], true);

    let outcome = app
        .dispatch("ui.voice_fix_error", json!({ "code": "tts_failed" }))
        .await
        .unwrap();
    assert_eq!(outcome["navigate"], "/settings");
    assert_eq!(outcome["settingsSection"], "voice");
    assert_eq!(outcome["openStar"], false);

    let _ = app.dispatch("ui.close_overlay", Value::Null).await.unwrap();
}
