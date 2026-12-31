use crate::common;
use crate::ui_queue_menus_support;

use sc_cache::Cache;
use scd_host::{
    UI_CONTEXT_MENU_KEY, UI_LIBRARY_COLLECTION_KEY, UI_PLAYLIST_PICKER_KEY, UI_SELECTION_KEY,
};
use serde_json::{Value, json};
use ui_queue_menus_support::{start_host, track, wait_slice};

async fn track_act(f: &common::Fixture, c: &str, urn: &str, id: &str, extra: Value) -> Value {
    let mut open = json!({ "urn": urn, "surface": "library", "x": 100.0, "y": 120.0 });
    if let (Some(dst), Some(src)) = (open.as_object_mut(), extra.as_object()) {
        for (k, v) in src {
            dst.insert(k.clone(), v.clone());
        }
    }
    f.rpc(c, "ui.menu_open_track", open).await;
    wait_slice(f, "track menu", UI_CONTEXT_MENU_KEY, |v| !v.is_null()).await;
    f.rpc(c, "ui.menu_run", json!({ "id": id })).await
}

async fn pl_act(f: &common::Fixture, c: &str, urn: &str, id: &str) -> Value {
    f.rpc(
        c,
        "ui.menu_open_playlist",
        json!({ "urn": urn, "x": 100.0, "y": 120.0 }),
    )
    .await;
    wait_slice(f, "playlist menu", UI_CONTEXT_MENU_KEY, |v| !v.is_null()).await;
    f.rpc(c, "ui.menu_run", json!({ "id": id })).await
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn track_and_playlist_context_menu_actions_drive_player_library_cache_and_navigation() {
    let (_api, f, c) = start_host().await;
    f.rpc(
        &c,
        "ui.library_mount",
        json!({ "mode": "collection", "section": "likes" }),
    )
    .await;
    wait_slice(&f, "likes", UI_LIBRARY_COLLECTION_KEY, |v| {
        v["tracks"].as_array().is_some_and(|a| a.len() == 60)
    })
    .await;

    let base = vec![
        track(10, "Song 10", "Artist"),
        track(11, "Song 11", "Artist"),
    ];
    f.rpc(
        &c,
        "player.play",
        json!({ "track": base[0], "queue": base }),
    )
    .await;
    wait_slice(&f, "base queue", sc_player::QUEUE_KEY, |q| {
        q["tracks"].as_array().is_some_and(|a| a.len() == 2)
    })
    .await;

    let t1 = "soundcloud:tracks:1";
    let t2 = "soundcloud:tracks:2";
    let t3 = "soundcloud:tracks:3";
    let t4 = "soundcloud:tracks:4";
    let t5 = "soundcloud:tracks:5";

    track_act(&f, &c, t1, "play_next", json!({})).await;
    wait_slice(&f, "play_next", sc_player::QUEUE_KEY, |q| {
        q["tracks"] == json!(["soundcloud:tracks:10", t1, "soundcloud:tracks:11"])
    })
    .await;

    track_act(&f, &c, t2, "play_last", json!({})).await;
    wait_slice(&f, "play_last", sc_player::QUEUE_KEY, |q| {
        q["tracks"] == json!(["soundcloud:tracks:10", t1, "soundcloud:tracks:11", t2])
    })
    .await;

    track_act(
        &f,
        &c,
        t1,
        "remove_from_queue",
        json!({ "surface": "queue", "queue_index": 1 }),
    )
    .await;
    wait_slice(&f, "remove_from_queue", sc_player::QUEUE_KEY, |q| {
        q["tracks"] == json!(["soundcloud:tracks:10", "soundcloud:tracks:11", t2])
    })
    .await;

    track_act(
        &f,
        &c,
        t3,
        "toggle_select",
        json!({ "selection_key": "ui_selection:library:likes" }),
    )
    .await;
    wait_slice(&f, "toggle_select", UI_SELECTION_KEY, |v| v["count"] == 1).await;
    f.rpc(&c, "ui.selection_clear", json!(null)).await;

    track_act(&f, &c, t3, "toggle_like", json!({})).await;
    common::eventually("toggle_like", || {
        let store = f.host.app().store().clone();
        async move {
            store
                .get("reaction:soundcloud:tracks:3")
                .is_none_or(|v| v.value["liked"] == false)
        }
    })
    .await;

    track_act(&f, &c, t3, "toggle_dislike", json!({})).await;
    wait_slice(&f, "toggle_dislike", "reaction:soundcloud:tracks:3", |v| {
        v["disliked"] == true
    })
    .await;

    track_act(&f, &c, t4, "add_to_playlist", json!({})).await;
    wait_slice(&f, "picker", UI_PLAYLIST_PICKER_KEY, |v| v["open"] == true).await;
    f.rpc(&c, "ui.picker_close", json!(null)).await;

    track_act(&f, &c, t5, "save_offline", json!({})).await;
    common::eventually("save_offline pins the track", || {
        let cache = f.host.app().state::<Cache>().clone();
        async move { cache.is_pinned(t5) }
    })
    .await;

    assert_eq!(
        track_act(&f, &c, t5, "open_track", json!({})).await["navigate"],
        "/track/soundcloud%3Atracks%3A5"
    );
    assert_eq!(
        track_act(&f, &c, t5, "open_artist", json!({})).await["navigate"],
        "/user/soundcloud%3Ausers%3A105"
    );
    let link = track_act(&f, &c, t5, "copy_link", json!({})).await;
    assert_eq!(link["copy_kind"], "link");
    assert!(
        link["copy_text"]
            .as_str()
            .unwrap()
            .contains("soundcloud.com")
    );

    f.rpc(
        &c,
        "ui.library_mount",
        json!({ "mode": "collection", "section": "playlists" }),
    )
    .await;
    wait_slice(&f, "playlists", UI_LIBRARY_COLLECTION_KEY, |v| {
        v["created_playlists"]
            .as_array()
            .is_some_and(|a| !a.is_empty())
    })
    .await;

    let pl = "soundcloud:playlists:501";
    assert_eq!(
        pl_act(&f, &c, pl, "pl_open").await["navigate"],
        "/playlist/soundcloud%3Aplaylists%3A501"
    );
    assert_eq!(
        pl_act(&f, &c, pl, "pl_open_author").await["navigate"],
        "/user/soundcloud%3Ausers%3A42"
    );
    assert_eq!(
        pl_act(&f, &c, pl, "pl_copy_title").await["copy_text"],
        "My Mix"
    );
    assert_eq!(
        pl_act(&f, &c, pl, "pl_copy_link").await["copy_kind"],
        "link"
    );

    pl_act(&f, &c, pl, "pl_toggle_pin").await;
    wait_slice(&f, "playlist pinned", scd_settings::SLICE_KEY, |v| {
        v["pinned_playlists"]
            .as_array()
            .is_some_and(|a| a.iter().any(|p| p["urn"] == pl))
    })
    .await;

    pl_act(&f, &c, pl, "pl_play").await;
    wait_slice(&f, "pl_play", sc_player::QUEUE_KEY, |q| {
        q["tracks"] == json!([t1, t2]) && q["context"]["kind"] == "playlist"
    })
    .await;
}
