use crate::ui_queue_menus_support;

use scd_host::{
    UI_CONTEXT_MENU_KEY, UI_LIBRARY_COLLECTION_KEY, UI_QUEUE_HEAD_KEY, UI_QUEUE_LIST_KEY,
    UI_SELECTION_KEY, UI_SHELL_KEY, UI_TOASTS_KEY,
};
use serde_json::{Value, json};
use ui_queue_menus_support::{start_host, track, wait_slice};

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn queue_projection_grouping_reorder_clear_undo_and_played_toggle() {
    let (_api, fixture, cookie) = start_host().await;
    let list: Vec<Value> = (1..=6)
        .map(|i| track(i, &format!("Song {i}"), &format!("Artist {i}")))
        .collect();
    fixture
        .rpc(
            &cookie,
            "player.play",
            json!({ "track": list[0], "queue": list }),
        )
        .await;
    fixture
        .rpc(&cookie, "player.play_index", json!({ "index": 2 }))
        .await;
    fixture
        .rpc(
            &cookie,
            "player.queue_set_origin",
            json!({ "urn": "soundcloud:tracks:4", "origin": "added" }),
        )
        .await;
    fixture
        .rpc(
            &cookie,
            "player.queue_set_origin",
            json!({ "urn": "soundcloud:tracks:6", "origin": "auto" }),
        )
        .await;
    fixture
        .rpc(&cookie, "ui.set_queue_open", json!({ "open": true }))
        .await;

    wait_slice(&fixture, "queue head synced", UI_QUEUE_HEAD_KEY, |v| {
        v["upcoming_count"] == 3
            && v["upcoming_duration_ms"] == 555_000
            && v["has_tracks"] == true
            && v["empty"] == false
            && v["starting_wave"] == false
    })
    .await;
    wait_slice(&fixture, "queue list grouped", UI_QUEUE_LIST_KEY, |v| {
        let items = v["items"].as_array().map(Vec::as_slice).unwrap_or(&[]);
        items
            .iter()
            .any(|i| i["kind"] == "played" && i["count"] == 2 && i["open"] == false)
            && items
                .iter()
                .any(|i| i["kind"] == "section" && i["group"] == "added")
            && items
                .iter()
                .any(|i| i["kind"] == "section" && i["group"] == "context")
            && items
                .iter()
                .any(|i| i["kind"] == "section" && i["group"] == "auto")
    })
    .await;

    let open = fixture
        .rpc(&cookie, "ui.queue_toggle_played", json!(null))
        .await;
    assert_eq!(open, json!(true));
    wait_slice(&fixture, "played rows visible", UI_QUEUE_LIST_KEY, |v| {
        let items = v["items"].as_array().map(Vec::as_slice).unwrap_or(&[]);
        items
            .iter()
            .any(|i| i["kind"] == "track" && i["tone"] == "played")
            && items
                .iter()
                .any(|i| i["kind"] == "track" && i["tone"] == "now")
    })
    .await;

    fixture
        .rpc(&cookie, "player.queue_move", json!({ "from": 4, "to": 3 }))
        .await;
    wait_slice(&fixture, "queue moved", UI_QUEUE_LIST_KEY, |v| {
        let items = v["items"].as_array().map(Vec::as_slice).unwrap_or(&[]);
        items
            .iter()
            .any(|i| i["kind"] == "track" && i["index"] == 3 && i["urn"] == "soundcloud:tracks:5")
    })
    .await;

    fixture
        .rpc(&cookie, "player.queue_remove", json!({ "index": 3 }))
        .await;
    wait_slice(&fixture, "queue removed", UI_QUEUE_HEAD_KEY, |v| {
        v["upcoming_count"] == 2
    })
    .await;

    let cleared = fixture.rpc(&cookie, "ui.queue_clear", json!(null)).await;
    assert_eq!(cleared, json!(5));
    wait_slice(&fixture, "undo clear toast", UI_TOASTS_KEY, |v| {
        v.as_array().is_some_and(|arr| {
            arr.iter()
                .any(|t| t["key"] == "queue.cleared" && t["action_key"] == "undo_queue_clear")
        })
    })
    .await;

    fixture
        .rpc(&cookie, "player.queue_undo_clear", json!(null))
        .await;
    wait_slice(&fixture, "queue restored", UI_QUEUE_HEAD_KEY, |v| {
        v["upcoming_count"] == 2 && v["empty"] == false
    })
    .await;

    fixture
        .rpc(&cookie, "ui.set_queue_open", json!({ "open": false }))
        .await;
    fixture
        .rpc(&cookie, "ui.set_queue_open", json!({ "open": true }))
        .await;
    wait_slice(
        &fixture,
        "played resets on reopen",
        UI_QUEUE_LIST_KEY,
        |v| {
            let items = v["items"].as_array().map(Vec::as_slice).unwrap_or(&[]);
            items
                .iter()
                .any(|i| i["kind"] == "played" && i["open"] == false)
        },
    )
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn selection_shift_range_actions_route_and_escape_priority() {
    let (_api, fixture, cookie) = start_host().await;
    fixture
        .rpc(
            &cookie,
            "ui.library_mount",
            json!({ "mode": "collection", "section": "likes" }),
        )
        .await;
    wait_slice(&fixture, "likes loaded", UI_LIBRARY_COLLECTION_KEY, |v| {
        v["tracks"].as_array().is_some_and(|a| a.len() == 60)
            && v["selection_key"] == "ui_selection:library:likes"
    })
    .await;

    fixture
        .rpc(
            &cookie,
            "ui.selection_click",
            json!({
                "key": "ui_selection:library:likes",
                "urn": "soundcloud:tracks:1",
                "mode": "toggle"
            }),
        )
        .await;
    fixture
        .rpc(
            &cookie,
            "ui.selection_click",
            json!({
                "key": "ui_selection:library:likes",
                "urn": "soundcloud:tracks:50",
                "mode": "range"
            }),
        )
        .await;
    wait_slice(&fixture, "50 selected", UI_SELECTION_KEY, |v| {
        v["count"] == 50 && v["active_key"] == "ui_selection:library:likes"
    })
    .await;
    wait_slice(
        &fixture,
        "selection list slice",
        "ui_selection:library:likes",
        |v| {
            v["count"] == 50
                && v["picked"]["soundcloud:tracks:1"] == true
                && v["picked"]["soundcloud:tracks:50"] == true
        },
    )
    .await;

    fixture
        .rpc(&cookie, "ui.set_queue_open", json!({ "open": true }))
        .await;
    fixture
        .rpc(
            &cookie,
            "ui.menu_open_track",
            json!({
                "urn": "soundcloud:tracks:1",
                "surface": "library",
                "x": 120.0,
                "y": 140.0
            }),
        )
        .await;
    wait_slice(&fixture, "menu opened", UI_CONTEXT_MENU_KEY, |v| {
        !v.is_null()
    })
    .await;

    fixture.rpc(&cookie, "ui.close_overlay", json!(null)).await;
    wait_slice(&fixture, "esc 1 closes menu", UI_CONTEXT_MENU_KEY, |v| {
        v.is_null()
    })
    .await;
    assert_eq!(
        fixture
            .host
            .app()
            .store()
            .get(UI_SELECTION_KEY)
            .unwrap()
            .value["count"],
        50
    );

    fixture.rpc(&cookie, "ui.close_overlay", json!(null)).await;
    wait_slice(&fixture, "esc 2 clears selection", UI_SELECTION_KEY, |v| {
        v["count"] == 0
    })
    .await;
    assert_eq!(
        fixture.host.app().store().get(UI_SHELL_KEY).unwrap().value["queue_open"],
        true
    );

    fixture.rpc(&cookie, "ui.close_overlay", json!(null)).await;
    wait_slice(&fixture, "esc 3 closes queue", UI_SHELL_KEY, |v| {
        v["queue_open"] == false
    })
    .await;

    for id in [1, 2, 3] {
        fixture
            .rpc(
                &cookie,
                "ui.selection_click",
                json!({
                    "key": "ui_selection:library:likes",
                    "urn": format!("soundcloud:tracks:{id}"),
                    "mode": "toggle"
                }),
            )
            .await;
    }
    let shuffled = fixture
        .rpc(&cookie, "ui.selection_shuffle", json!(null))
        .await;
    assert_eq!(shuffled, json!(3));
    wait_slice(
        &fixture,
        "shuffle clears context",
        sc_player::QUEUE_KEY,
        |v| v["tracks"].as_array().is_some_and(|a| a.len() == 3) && v["context"].is_null(),
    )
    .await;

    fixture
        .rpc(
            &cookie,
            "ui.selection_click",
            json!({
                "key": "ui_selection:library:likes",
                "urn": "soundcloud:tracks:4",
                "mode": "toggle"
            }),
        )
        .await;
    fixture
        .rpc(&cookie, "ui.set_route", json!({ "pathname": "/home" }))
        .await;
    wait_slice(
        &fixture,
        "route change clears selection",
        UI_SELECTION_KEY,
        |v| v["count"] == 0,
    )
    .await;
}
