use crate::common;

use scd_host::{MINIPLAYER_SLICE_KEY, MiniPlayerStatus};
use scd_settings::{MiniPlayerGameLook, MiniPlayerMode};
use serde_json::{Value, json};

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn miniplayer_modes_clickthrough_rules_and_settings_search_work() {
    let fixture = common::start().await;
    let app = fixture.host.app();

    let status: MiniPlayerStatus = serde_json::from_value(
        app.dispatch("miniplayer.status", Value::Null)
            .await
            .unwrap(),
    )
    .unwrap();
    assert!(!status.open);
    assert_eq!(status.mode, MiniPlayerMode::Normal);
    assert_eq!(status.game_look, MiniPlayerGameLook::Compact);
    assert!(!status.game_animations);
    assert!(!status.click_through);

    let err = app
        .dispatch("miniplayer.set_click_through", json!({ "enabled": true }))
        .await
        .unwrap_err();
    assert!(err.message.contains("game mode"), "{}", err.message);

    let game: MiniPlayerStatus = serde_json::from_value(
        app.dispatch("miniplayer.set_mode", json!({ "mode": "game" }))
            .await
            .unwrap(),
    )
    .unwrap();
    assert_eq!(game.mode, MiniPlayerMode::Game);
    assert!(!game.click_through);

    let ct: MiniPlayerStatus = serde_json::from_value(
        app.dispatch("miniplayer.set_click_through", json!({ "enabled": true }))
            .await
            .unwrap(),
    )
    .unwrap();
    assert!(ct.click_through);

    let slice = app.store().get(MINIPLAYER_SLICE_KEY).unwrap();
    assert_eq!(slice.value["mode"], "game");
    assert_eq!(slice.value["click_through"], true);

    let back: MiniPlayerStatus = serde_json::from_value(
        app.dispatch("miniplayer.set_mode", json!({ "mode": "normal" }))
            .await
            .unwrap(),
    )
    .unwrap();
    assert_eq!(back.mode, MiniPlayerMode::Normal);
    assert!(!back.click_through);

    let patched = app
        .dispatch(
            "settings.desktop_patch",
            json!({
                "mini_player_game_look": "full",
                "mini_player_game_animations": true
            }),
        )
        .await
        .unwrap();
    assert_eq!(patched["mini_player_game_look"], "full");
    assert_eq!(patched["mini_player_game_animations"], true);
    assert!(patched.get("clickThrough").is_none());

    let en_search = app
        .dispatch("ui.settings_search", json!({ "query": "game mode" }))
        .await
        .unwrap();
    let en_ids: Vec<&str> = en_search["results"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|r| r["id"].as_str())
        .collect();
    assert!(
        en_ids.contains(&"settings.miniPlayerMode"),
        "expected settings.miniPlayerMode in {en_ids:?}"
    );

    let _ = app
        .dispatch("settings.patch", json!({ "language": "ru" }))
        .await
        .unwrap();
    let ru_search = app
        .dispatch("ui.settings_search", json!({ "query": "игровой режим" }))
        .await
        .unwrap();
    let ru_ids: Vec<&str> = ru_search["results"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|r| r["id"].as_str())
        .collect();
    assert!(
        ru_ids.contains(&"settings.miniPlayerMode"),
        "expected settings.miniPlayerMode in {ru_ids:?}"
    );
}
