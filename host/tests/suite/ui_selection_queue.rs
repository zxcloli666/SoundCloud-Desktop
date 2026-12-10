use crate::common;
use crate::ui_queue_menus_support;

use scd_host::{UI_LIBRARY_COLLECTION_KEY, UI_SELECTION_KEY};
use serde_json::json;
use ui_queue_menus_support::{start_host, track, wait_slice};

async fn toggle_pick(fixture: &common::Fixture, cookie: &str, ids: &[u64]) {
    for id in ids {
        fixture
            .rpc(
                cookie,
                "ui.selection_click",
                json!({
                    "key": "ui_selection:library:likes",
                    "urn": format!("soundcloud:tracks:{id}"),
                    "mode": "toggle"
                }),
            )
            .await;
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn selection_queue_next_and_queue_end_insert_selected_tracks() {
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
    })
    .await;

    let base = vec![
        track(10, "Song 10", "Artist"),
        track(11, "Song 11", "Artist"),
    ];
    fixture
        .rpc(
            &cookie,
            "player.play",
            json!({ "track": base[0], "queue": base }),
        )
        .await;
    wait_slice(&fixture, "initial queue ready", sc_player::QUEUE_KEY, |q| {
        q["tracks"] == json!(["soundcloud:tracks:10", "soundcloud:tracks:11"])
    })
    .await;

    toggle_pick(&fixture, &cookie, &[1, 2]).await;
    assert_eq!(
        fixture
            .rpc(&cookie, "ui.selection_queue_next", json!(null))
            .await,
        json!(2)
    );
    wait_slice(&fixture, "queued next", sc_player::QUEUE_KEY, |q| {
        q["tracks"]
            == json!([
                "soundcloud:tracks:10",
                "soundcloud:tracks:1",
                "soundcloud:tracks:2",
                "soundcloud:tracks:11"
            ])
    })
    .await;
    wait_slice(&fixture, "selection cleared", UI_SELECTION_KEY, |v| {
        v["count"] == 0
    })
    .await;

    toggle_pick(&fixture, &cookie, &[3, 4]).await;
    assert_eq!(
        fixture
            .rpc(&cookie, "ui.selection_queue_end", json!(null))
            .await,
        json!(2)
    );
    wait_slice(&fixture, "queued at end", sc_player::QUEUE_KEY, |q| {
        q["tracks"]
            == json!([
                "soundcloud:tracks:10",
                "soundcloud:tracks:1",
                "soundcloud:tracks:2",
                "soundcloud:tracks:11",
                "soundcloud:tracks:3",
                "soundcloud:tracks:4"
            ])
    })
    .await;
}
