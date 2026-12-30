use crate::common;
use crate::rooms_support as support;

use std::collections::HashMap;

use common::{FAKE_TOKEN, eventually, flush_host, set_surface_and_settle};
use sc_app::Change;
use sc_auth::Auth;
use sc_player::Player;
use scd_host::{
    UI_CHAT_ROOM_COVER_KEY, UI_CHAT_ROOM_HEADER_KEY, UI_CHAT_ROOM_MEMBERS_KEY,
    UI_CHAT_ROOM_RULES_KEY, UI_CHAT_ROOM_SHELL_KEY, UI_CHAT_ROOM_SLEEVE_KEY,
    UI_CHAT_ROOM_SUGGEST_KEY, UI_TOASTS_KEY,
};
use serde_json::{Value, json};
use support::playback::{playback_rooms_server, track_with_art};
use support::{HOST_CODE, point_api, rooms_server, store_slice, track};

const ROOM_UI_KEYS: &[&str] = &[
    UI_CHAT_ROOM_SHELL_KEY,
    UI_CHAT_ROOM_HEADER_KEY,
    UI_CHAT_ROOM_SLEEVE_KEY,
    UI_CHAT_ROOM_MEMBERS_KEY,
    UI_CHAT_ROOM_RULES_KEY,
    UI_CHAT_ROOM_COVER_KEY,
    UI_CHAT_ROOM_SUGGEST_KEY,
];

async fn sign_in(host: &scd_host::Host) {
    let app = host.app();
    app.state::<Auth>().set_session(FAKE_TOKEN).await.unwrap();
    eventually("signed-in profile loads", || async {
        app.state::<Auth>().session().user.is_some()
    })
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn chat_room_slices_overlays_and_error_toast() {
    let (server, _state, _gate) = rooms_server().await;
    let base = server.base.clone();
    let fixture = common::start_custom(|_| {}, move |setup| point_api(setup, base)).await;
    sign_in(&fixture.host).await;

    let cookie = fixture.login().await;
    fixture
        .rpc(
            &cookie,
            "rooms.create",
            json!({ "public": false, "title": "Night Mix" }),
        )
        .await;

    eventually("chat room slices populate", || async {
        let shell = store_slice(&fixture.host, UI_CHAT_ROOM_SHELL_KEY);
        let header = store_slice(&fixture.host, UI_CHAT_ROOM_HEADER_KEY);
        let members = store_slice(&fixture.host, UI_CHAT_ROOM_MEMBERS_KEY);
        let rules = store_slice(&fixture.host, UI_CHAT_ROOM_RULES_KEY);
        shell["active"] == true
            && shell["is_host"] == true
            && header["code"] == HOST_CODE
            && header["invite_text"]
                .as_str()
                .is_some_and(|t| t.contains(HOST_CODE))
            && members["member_count"] == 1
            && rules["chat_enabled"] == true
            && rules["slow_options"]
                .as_array()
                .is_some_and(|a| a.len() == 4)
    })
    .await;

    fixture
        .rpc(
            &cookie,
            "ui.chat_room_set_public",
            json!({ "public": true }),
        )
        .await;
    eventually("header reflects public toggle", || async {
        let header = store_slice(&fixture.host, UI_CHAT_ROOM_HEADER_KEY);
        let rules = store_slice(&fixture.host, UI_CHAT_ROOM_RULES_KEY);
        header["public"] == true
            && header["public_busy"] == false
            && rules["image_options"]
                .as_array()
                .is_some_and(|a| a.len() == 2)
    })
    .await;

    fixture
        .rpc(&cookie, "ui.chat_room_cover_open", json!(null))
        .await;
    eventually("cover picker opens", || async {
        store_slice(&fixture.host, UI_CHAT_ROOM_COVER_KEY)["open"] == true
    })
    .await;
    fixture.rpc(&cookie, "ui.close_overlay", json!(null)).await;
    eventually("cover picker closes on escape", || async {
        store_slice(&fixture.host, UI_CHAT_ROOM_COVER_KEY)["open"] == false
    })
    .await;

    let settings_path = format!("/chat/rooms/{HOST_CODE}/settings");
    let requests = server.count(&settings_path);
    fixture
        .rpc(
            &cookie,
            "ui.chat_room_cover_apply",
            json!({ "cover": null }),
        )
        .await;
    assert_eq!(server.count(&settings_path), requests);

    fixture
        .rpc(&cookie, "ui.chat_room_suggest_open", json!(null))
        .await;
    fixture
        .rpc(
            &cookie,
            "ui.chat_room_suggest_query",
            json!({ "query": "synth" }),
        )
        .await;
    eventually("suggest opens with query", || async {
        let s = store_slice(&fixture.host, UI_CHAT_ROOM_SUGGEST_KEY);
        s["open"] == true && s["query"] == "synth"
    })
    .await;
    fixture.rpc(&cookie, "ui.close_overlay", json!(null)).await;
    eventually("suggest closes on escape", || async {
        store_slice(&fixture.host, UI_CHAT_ROOM_SUGGEST_KEY)["open"] == false
    })
    .await;

    fixture
        .rpc(
            &cookie,
            "ui.chat_room_suggest_query",
            json!({ "query": "late query" }),
        )
        .await;
    fixture
        .rpc(&cookie, "ui.chat_room_suggest_open", json!(null))
        .await;
    let suggest = store_slice(&fixture.host, UI_CHAT_ROOM_SUGGEST_KEY);
    assert_eq!(suggest["query"], "");
    fixture.rpc(&cookie, "ui.close_overlay", json!(null)).await;

    fixture
        .rpc(&cookie, "ui.chat_room_set_chat", json!({ "on": false }))
        .await;
    eventually("failed chat rule pushes room error toast", || async {
        let toasts = store_slice(&fixture.host, UI_TOASTS_KEY);
        toasts.as_array().is_some_and(|items| {
            items.iter().any(|t| {
                t["key"]
                    .as_str()
                    .is_some_and(|k| k.starts_with("chat.room.errors."))
            })
        })
    })
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn chat_room_track_change_publishes_only_sleeve() {
    let art1 = "https://i1.sndcdn.com/artworks-one-t500x500.jpg";
    let art2 = "https://i1.sndcdn.com/artworks-two-t500x500.jpg";
    let t1 = track_with_art(1, art1);
    let t2 = track_with_art(2, art2);
    let mut map = HashMap::new();
    map.insert("soundcloud:tracks:1".to_owned(), t1.clone());
    map.insert("soundcloud:tracks:2".to_owned(), t2.clone());
    let server = playback_rooms_server(map).await;
    let base = server.base.clone();
    let fixture = common::start_custom(|_| {}, move |setup| point_api(setup, base)).await;
    sign_in(&fixture.host).await;

    let cookie = fixture.login().await;
    fixture
        .rpc(
            &cookie,
            "rooms.create",
            json!({ "public": false, "title": "Night Mix" }),
        )
        .await;
    eventually("room live", || async {
        store_slice(&fixture.host, UI_CHAT_ROOM_SHELL_KEY)["active"] == true
    })
    .await;

    fixture
        .rpc(&cookie, "player.play", json!({ "track": t1 }))
        .await;
    eventually("sleeve reflects first track", || async {
        store_slice(&fixture.host, UI_CHAT_ROOM_SLEEVE_KEY)["cover_raw"] == art1
    })
    .await;

    flush_host(&fixture).await;
    let mut rx = fixture.host.app().store().bus().subscribe();
    while rx.try_recv().is_ok() {}

    fixture
        .rpc(&cookie, "player.play", json!({ "track": t2 }))
        .await;
    eventually("sleeve reflects second track", || async {
        store_slice(&fixture.host, UI_CHAT_ROOM_SLEEVE_KEY)["cover_raw"] == art2
    })
    .await;
    flush_host(&fixture).await;

    let mut published = Vec::new();
    while let Ok(change) = rx.try_recv() {
        if let Change::Slice(changed) = change
            && ROOM_UI_KEYS.contains(&changed.key.as_ref())
        {
            published.push(changed.key.to_string());
        }
    }
    assert!(published.iter().any(|k| k == UI_CHAT_ROOM_SLEEVE_KEY));
    for forbidden in [
        UI_CHAT_ROOM_SHELL_KEY,
        UI_CHAT_ROOM_HEADER_KEY,
        UI_CHAT_ROOM_MEMBERS_KEY,
        UI_CHAT_ROOM_RULES_KEY,
    ] {
        assert!(
            !published.iter().any(|k| k == forbidden),
            "track change must not publish {forbidden}, saw {published:?}"
        );
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn chat_room_hidden_window_publishes_zero_and_keeps_playback_running() {
    let (server, _state, _gate) = rooms_server().await;
    let base = server.base.clone();
    let fixture = common::start_custom(|_| {}, move |setup| point_api(setup, base)).await;
    sign_in(&fixture.host).await;

    let cookie = fixture.login().await;
    fixture
        .rpc(
            &cookie,
            "rooms.create",
            json!({ "public": false, "title": "Night Mix" }),
        )
        .await;
    eventually("room live", || async {
        store_slice(&fixture.host, UI_CHAT_ROOM_SHELL_KEY)["active"] == true
    })
    .await;

    fixture
        .rpc(&cookie, "player.play", json!({ "track": track() }))
        .await;
    eventually("playback started", || {
        let player = fixture.host.app().state::<Player>().clone();
        async move { player.now().playing }
    })
    .await;

    let mut rx = fixture.host.app().store().bus().subscribe();
    set_surface_and_settle(&fixture, false).await;
    while rx.try_recv().is_ok() {}

    fixture
        .rpc(&cookie, "rooms.set_public", json!({ "public": true }))
        .await;
    flush_host(&fixture).await;

    let mut hidden_publishes = 0usize;
    while let Ok(change) = rx.try_recv() {
        if let Change::Slice(changed) = change
            && ROOM_UI_KEYS.contains(&changed.key.as_ref())
        {
            hidden_publishes += 1;
        }
    }
    assert_eq!(hidden_publishes, 0);
    assert!(fixture.host.app().state::<Player>().now().playing);

    fixture.host.set_surface("main", true);
    eventually("header caught up after show", || async {
        store_slice(&fixture.host, UI_CHAT_ROOM_HEADER_KEY)["public"] == true
    })
    .await;
    flush_host(&fixture).await;

    let mut by_key: HashMap<String, Vec<Value>> = HashMap::new();
    while let Ok(change) = rx.try_recv() {
        if let Change::Slice(changed) = change
            && ROOM_UI_KEYS.contains(&changed.key.as_ref())
        {
            by_key
                .entry(changed.key.to_string())
                .or_default()
                .push((*changed.value).clone());
        }
    }
    assert!(by_key.contains_key(UI_CHAT_ROOM_HEADER_KEY));
    for (key, vals) in &by_key {
        assert!(
            vals.windows(2).all(|w| w[0] != w[1]),
            "consecutive equal publishes on {key}"
        );
    }
}
