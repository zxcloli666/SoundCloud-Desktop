use crate::common;
#[path = "ui_voice_support/mod.rs"]
mod support;

use scd_host::{
    UI_ROUTE_KEY, UI_VOICE_HEARD_KEY, UI_VOICE_ISLAND_KEY, UI_VOICE_MIC_KEY, UI_VOICE_REPLY_KEY,
};
use scd_voice_agent::{
    Slices, VoiceAccess, VoiceChatPhase, VoiceErrorCode, VoiceHeard, VoiceIslandView, VoiceMic,
    VoiceModelId, VoiceModelInfo, VoiceModelProgress, VoiceModelState, VoiceModels, VoicePhase,
    VoiceReply, VoiceSetup, VoiceSource, VoiceState,
};
use serde_json::{Value, json};
use support::{collect_voice_slices, island, run_screen_tool, settle, wait_voice_slices};

#[tokio::test]
async fn ui_voice_hidden_publishes_zero_slices_and_rebuilds_once_on_show() {
    let fixture = common::start().await;
    let app = fixture.host.app();
    let (store, slices) = (app.store(), app.state::<Slices>());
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
    slices.island.set(island(VoiceIslandView::Listening {
        source: Some(VoiceSource::Hotkey),
    }));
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
    assert!(collect_voice_slices(&mut bus).is_empty());

    fixture.host.set_surface("main", true);
    let shown = wait_voice_slices(
        &mut bus,
        &[UI_VOICE_ISLAND_KEY, UI_VOICE_HEARD_KEY, UI_VOICE_REPLY_KEY],
    )
    .await;
    assert!(shown.contains(&UI_VOICE_ISLAND_KEY.to_owned()));
    assert!(shown.contains(&UI_VOICE_HEARD_KEY.to_owned()));
    assert!(shown.contains(&UI_VOICE_REPLY_KEY.to_owned()));
    assert_eq!(
        shown
            .iter()
            .filter(|k| k.as_str() == UI_VOICE_ISLAND_KEY)
            .count(),
        1
    );
    assert_eq!(store.get(UI_VOICE_ISLAND_KEY).unwrap().value["shown"], true);
    assert_eq!(
        store.get(UI_VOICE_HEARD_KEY).unwrap().value["partial"],
        "play jazz"
    );
    assert_eq!(
        store.get(UI_VOICE_REPLY_KEY).unwrap().value["chunks"],
        json!(["Sure"])
    );

    slices.heard.put(VoiceHeard {
        partial: "play jazz".into(),
        final_text: String::new(),
    });
    settle().await;
    assert!(
        collect_voice_slices(&mut bus)
            .iter()
            .all(|k| k != UI_VOICE_HEARD_KEY)
    );

    slices.island.set(island(VoiceIslandView::Hidden));
    settle().await;
    let _ = collect_voice_slices(&mut bus);
    slices.state.put(VoiceState::default());
    settle().await;
    assert!(
        collect_voice_slices(&mut bus)
            .iter()
            .all(|k| k != UI_VOICE_ISLAND_KEY)
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ui_voice_route_section_drop_and_screen_page_from_route() {
    let fixture = common::start().await;
    let app = fixture.host.app().clone();
    let (store, slices) = (app.store(), app.state::<Slices>());
    fixture.host.set_surface("main", true);
    settle().await;

    let route = app
        .dispatch("ui.set_route", json!({ "pathname": "/settings" }))
        .await
        .unwrap();
    assert_eq!(route["page"], "settings");
    assert!(route["settingsSection"].is_null());

    slices.models.put(VoiceModels {
        models: vec![VoiceModelInfo {
            id: VoiceModelId::QwenLoli,
            kind: "tts".into(),
            language: "ru".into(),
            size: 1000,
            done: 0,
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
    assert_eq!(
        store.get(UI_VOICE_ISLAND_KEY).unwrap().value["download"]["percent"],
        40
    );

    let route = app
        .dispatch("ui.set_settings_section", json!({ "section": "voice" }))
        .await
        .unwrap();
    assert_eq!(route["settingsSection"], "voice");
    settle().await;
    assert_eq!(
        store.get(UI_VOICE_ISLAND_KEY).unwrap().value["shown"],
        false
    );

    let route = app
        .dispatch("ui.set_route", json!({ "pathname": "/library" }))
        .await
        .unwrap();
    assert_eq!(route["page"], "library");
    assert!(route["settingsSection"].is_null());
    assert!(store.get(UI_ROUTE_KEY).unwrap().value["settingsSection"].is_null());
    settle().await;
    assert_eq!(store.get(UI_VOICE_ISLAND_KEY).unwrap().value["shown"], true);

    let res = run_screen_tool(app.clone(), "Likes").await;
    assert_eq!(res["ok"], true);
    assert_eq!(res["screen"]["page"], "library");
    assert_eq!(res["screen"]["title"], "Likes");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn ui_voice_errors_propagate_without_engine_and_close_with_engine() {
    let disabled = common::start().await;
    let app = disabled.host.app();
    let (store, slices) = (app.store(), app.state::<Slices>());
    disabled.host.set_surface("main", true);
    settle().await;

    slices.island.set(island(VoiceIslandView::Chat {
        id: "c1".into(),
        heard: "what is this".into(),
        phase: VoiceChatPhase::Failed,
        undo: None,
        voice_lost: false,
        chars: 0,
    }));
    slices.reply.put(VoiceReply {
        id: "c1".into(),
        text: String::new(),
        marks: Vec::new(),
        done: true,
        failed: Some("rate_limited".into()),
    });
    settle().await;
    assert_eq!(
        store.get(UI_VOICE_ISLAND_KEY).unwrap().value["chatFailure"],
        "busy"
    );
    assert_eq!(
        store.get(UI_VOICE_REPLY_KEY).unwrap().value["failure"],
        "busy"
    );

    slices.island.set(island(VoiceIslandView::Error {
        code: VoiceErrorCode::NoModels,
    }));
    settle().await;
    assert_eq!(
        store.get(UI_VOICE_ISLAND_KEY).unwrap().value["fix"],
        "download"
    );

    let fix_err = app
        .dispatch("ui.voice_fix_error", json!({ "code": "tts_failed" }))
        .await
        .unwrap_err();
    assert_eq!(fix_err.code, "voice_unavailable");
    assert_eq!(
        slices.island.get().view,
        VoiceIslandView::Error {
            code: VoiceErrorCode::NoModels
        }
    );
    let search_err = app
        .dispatch("ui.voice_search", json!({ "query": "kavinsky" }))
        .await
        .unwrap_err();
    assert_eq!(search_err.code, "voice_unavailable");

    slices.access.put(VoiceAccess {
        star: true,
        mic: VoiceMic::Granted,
        models_ready: true,
        needed: Vec::new(),
    });
    app.dispatch("voice.patch", json!({ "enabled": true }))
        .await
        .unwrap();
    settle().await;
    assert_eq!(store.get(UI_VOICE_MIC_KEY).unwrap().value["visible"], true);
    drop(disabled);

    let running = common::start_custom(common::legacy_files, |setup| {
        setup.voice = VoiceSetup::system();
    })
    .await;
    let app = running.host.app();
    let slices = app.state::<Slices>();
    running.host.set_surface("main", true);
    settle().await;

    slices.island.set(island(VoiceIslandView::Error {
        code: VoiceErrorCode::TtsFailed,
    }));
    let outcome = app
        .dispatch("ui.voice_fix_error", json!({ "code": "tts_failed" }))
        .await
        .unwrap();
    assert_eq!(outcome["navigate"], "/settings");
    assert_eq!(outcome["settingsSection"], "voice");
    assert_eq!(slices.island.get().view, VoiceIslandView::Hidden);

    slices.island.set(island(VoiceIslandView::NotFound {
        heard: "nightcall".into(),
    }));
    app.dispatch("ui.voice_search", json!({ "query": "nightcall" }))
        .await
        .unwrap();
    assert_eq!(slices.island.get().view, VoiceIslandView::Hidden);
    app.dispatch("ui.close_overlay", Value::Null).await.unwrap();
}
