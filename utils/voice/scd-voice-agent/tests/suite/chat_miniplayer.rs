use crate::common;

use common::app_rig::AppRig;
use sc_rpc::RpcError;
use serde_json::json;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn disabled_mini_player_rejects_all_voice_commands() {
    let rig = AppRig::start(None);
    rig.slices.desktop.set(json!({"disable_mini_player": true}));
    for (name, args) in [
        ("mini_player", json!({"open": true})),
        ("mini_player_game_mode", json!({"on": true})),
        ("mini_player_click_through", json!({"on": true})),
    ] {
        assert_eq!(
            rig.run(name, args).result,
            json!({"ok":false,"reason":"mini_player_disabled"})
        );
    }
    assert!(rig.calls().is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn mini_player_voice_tools_control_open_mode_and_click_through() {
    let rig = AppRig::start(None);

    let open = rig.run("mini_player", json!({ "open": true }));
    assert_eq!(open.result, json!({ "ok": true, "open": true }));
    assert!(open.mark.ok);

    let close = rig.run("mini_player", json!({ "open": false }));
    assert_eq!(close.result, json!({ "ok": true, "open": false }));

    let game_on = rig.run("mini_player_game_mode", json!({ "on": true }));
    assert_eq!(game_on.result, json!({ "ok": true, "mode": "game" }));

    let game_off = rig.run("mini_player_game_mode", json!({ "on": false }));
    assert_eq!(game_off.result, json!({ "ok": true, "mode": "normal" }));

    let ct_on = rig.run("mini_player_click_through", json!({ "on": true }));
    assert_eq!(ct_on.result, json!({ "ok": true, "click_through": true }));

    let ct_off = rig.run("mini_player_click_through", json!({ "on": false }));
    assert_eq!(ct_off.result, json!({ "ok": true, "click_through": false }));

    assert_eq!(
        rig.calls(),
        vec![
            ("miniplayer.open".into(), json!(null)),
            ("miniplayer.close".into(), json!(null)),
            ("miniplayer.set_mode".into(), json!({ "mode": "game" })),
            ("miniplayer.set_mode".into(), json!({ "mode": "normal" })),
            (
                "miniplayer.set_click_through".into(),
                json!({ "enabled": true })
            ),
            (
                "miniplayer.set_click_through".into(),
                json!({ "enabled": false })
            ),
        ]
    );

    rig.on("miniplayer.set_click_through", |_, _, _| {
        Err(RpcError::new(
            RpcError::BAD_ARGS,
            "click-through is only available in game mode",
        ))
    });
    let rejected = rig.run("mini_player_click_through", json!({ "on": true }));
    assert_eq!(
        rejected.result,
        json!({ "ok": false, "reason": "game_mode_required" })
    );
    assert!(!rejected.mark.ok);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn mini_player_tools_hide_when_target_rpcs_missing() {
    let rig = AppRig::start_without(None, &["miniplayer.set_click_through"]);
    let names = rig.registry().names();
    assert!(names.contains(&"mini_player"));
    assert!(names.contains(&"mini_player_game_mode"));
    assert!(!names.contains(&"mini_player_click_through"));
}
