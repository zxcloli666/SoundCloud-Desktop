use crate::common;
use crate::rooms_support as support;

use std::time::Duration;

use common::{FAKE_TOKEN, eventually, slice, subscribe};
use sc_app::Change;
use sc_auth::Auth;
use sc_player::Player;
use scd_host::{
    UI_CHAT_BACKDROP_DIALOG_KEY, UI_TOGETHER_BACKDROP_KEY, UI_TOGETHER_LIVE_KEY,
    UI_TOGETHER_MEMBERS_KEY, UI_TOGETHER_OPEN_KEY, UI_TOGETHER_SHELL_KEY, UI_TOGETHER_SYNC_KEY,
    UI_TOGETHER_TRACK_KEY,
};
use serde_json::{Value, json};
use support::{HOST_CODE, INVITE_CODE, point_api, rooms_server, store_slice, track};

const TOGETHER_UI_KEYS: &[&str] = &[
    UI_TOGETHER_SHELL_KEY,
    UI_TOGETHER_LIVE_KEY,
    UI_TOGETHER_TRACK_KEY,
    UI_TOGETHER_MEMBERS_KEY,
    UI_TOGETHER_SYNC_KEY,
    UI_TOGETHER_OPEN_KEY,
    UI_TOGETHER_BACKDROP_KEY,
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
async fn together_ui_open_filter_live_invite_link_and_close_overlay() {
    let (server, _state, _gate) = rooms_server().await;
    let base = server.base.clone();
    let fixture = common::start_custom(|_| {}, move |setup| point_api(setup, base)).await;
    sign_in(&fixture.host).await;

    let cookie = fixture.login().await;
    let mut socket = fixture.socket(&cookie).await;
    let snapshot = subscribe(&mut socket, TOGETHER_UI_KEYS).await;
    assert_eq!(slice(&snapshot, UI_TOGETHER_SHELL_KEY)["open"], false);
    assert_eq!(slice(&snapshot, UI_TOGETHER_SHELL_KEY)["view"], "start");

    let toggled = fixture
        .rpc(&cookie, "ui.together_toggle", json!(null))
        .await;
    assert_eq!(toggled["open"], true);

    let view = fixture
        .rpc(
            &cookie,
            "ui.together_set_view",
            json!({ "view": "open_rooms" }),
        )
        .await;
    assert_eq!(view["view"], "open_rooms");

    eventually("open rooms loaded into ui.together_open", || async {
        let open = store_slice(&fixture.host, UI_TOGETHER_OPEN_KEY);
        open["loaded"] == true && open["rooms"].as_array().is_some_and(|r| r.len() == 1)
    })
    .await;

    let filtered = fixture
        .rpc(
            &cookie,
            "ui.together_set_open_filter",
            json!({ "query": "zzz-nomatch", "hide_full": false }),
        )
        .await;
    assert_eq!(filtered["rooms"].as_array().unwrap().len(), 0);
    assert_eq!(filtered["total_count"], 1);

    let unfiltered = fixture
        .rpc(
            &cookie,
            "ui.together_set_open_filter",
            json!({ "query": "dj", "hide_full": true }),
        )
        .await;
    assert_eq!(unfiltered["rooms"].as_array().unwrap().len(), 1);
    assert_eq!(unfiltered["rooms"][0]["host_id"], "99");
    assert_eq!(unfiltered["rooms"][0]["seat_ratio"], 200);

    fixture
        .rpc(
            &cookie,
            "rooms.create",
            json!({ "public": false, "title": "Night Mix" }),
        )
        .await;

    eventually("live projections populate", || async {
        let shell = store_slice(&fixture.host, UI_TOGETHER_SHELL_KEY);
        let live = store_slice(&fixture.host, UI_TOGETHER_LIVE_KEY);
        let members = store_slice(&fixture.host, UI_TOGETHER_MEMBERS_KEY);
        let sync = store_slice(&fixture.host, UI_TOGETHER_SYNC_KEY);
        shell["view"] == "live"
            && shell["in_room"] == true
            && live["active"] == true
            && live["code"] == HOST_CODE
            && live["invite_text"]
                .as_str()
                .is_some_and(|t| t.contains(HOST_CODE))
            && members["total"] == 1
            && sync["visible"] == true
            && sync["kind"] == "alone"
    })
    .await;

    fixture
        .rpc(
            &cookie,
            "ui.chat_backdrop_open",
            json!({ "kind": "picker", "scope": null }),
        )
        .await;
    let picker = store_slice(&fixture.host, UI_CHAT_BACKDROP_DIALOG_KEY);
    assert_eq!(picker["kind"], "picker");
    assert_eq!(picker["scene"], "room");

    fixture.rpc(&cookie, "ui.close_overlay", json!(null)).await;
    assert_eq!(
        store_slice(&fixture.host, UI_CHAT_BACKDROP_DIALOG_KEY)["kind"],
        Value::Null
    );
    assert_eq!(
        store_slice(&fixture.host, UI_TOGETHER_SHELL_KEY)["open"],
        true
    );

    fixture.rpc(&cookie, "ui.close_overlay", json!(null)).await;
    assert_eq!(
        store_slice(&fixture.host, UI_TOGETHER_SHELL_KEY)["open"],
        false
    );

    fixture.rpc(&cookie, "rooms.leave", json!(null)).await;
    let joined = fixture
        .rpc(
            &cookie,
            "ui.together_join_code",
            json!({ "input": format!("scd://invite?token={INVITE_CODE}") }),
        )
        .await;
    assert_eq!(joined["code"], INVITE_CODE);

    eventually("guest live view populated", || async {
        let live = store_slice(&fixture.host, UI_TOGETHER_LIVE_KEY);
        let members = store_slice(&fixture.host, UI_TOGETHER_MEMBERS_KEY);
        live["code"] == INVITE_CODE && live["is_host"] == false && members["total"] == 2
    })
    .await;

    fixture.rpc(&cookie, "rooms.leave", json!(null)).await;
    fixture
        .rpc(
            &cookie,
            "ui.together_set_open",
            json!({ "open": false, "view": null }),
        )
        .await;
    fixture
        .host
        .app()
        .dispatch(
            "link.incoming",
            json!({ "text": format!("scd://invite?token={INVITE_CODE}") }),
        )
        .await
        .unwrap();
    eventually("invite deep link opens together popover", || async {
        let shell = store_slice(&fixture.host, UI_TOGETHER_SHELL_KEY);
        shell["open"] == true && shell["in_room"] == true && shell["view"] == "live"
    })
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn together_ui_hidden_while_in_room_publishes_zero_and_rebuilds_once_on_show() {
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
    eventually("room is live", || async {
        store_slice(&fixture.host, UI_TOGETHER_LIVE_KEY)["active"] == true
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
    fixture.host.set_surface("main", false);
    eventually("drawing off", || {
        let app = fixture.host.app().clone();
        async move { !app.drawing() }
    })
    .await;
    tokio::time::sleep(Duration::from_millis(60)).await;
    while rx.try_recv().is_ok() {}

    fixture
        .rpc(&cookie, "rooms.set_public", json!({ "public": true }))
        .await;
    tokio::time::sleep(Duration::from_millis(120)).await;

    let mut hidden_publishes = 0usize;
    while let Ok(change) = rx.try_recv() {
        if let Change::Slice(changed) = change
            && TOGETHER_UI_KEYS.contains(&changed.key.as_ref())
        {
            hidden_publishes += 1;
        }
    }
    assert_eq!(
        hidden_publishes, 0,
        "hidden window must publish 0 ui.together_* slices"
    );
    assert!(
        fixture.host.app().state::<Player>().now().playing,
        "playback must keep going while hidden in a room"
    );

    fixture.host.set_surface("main", true);
    eventually("ui.together_live caught up after show", || async {
        store_slice(&fixture.host, UI_TOGETHER_LIVE_KEY)["public"] == true
    })
    .await;
    tokio::time::sleep(Duration::from_millis(80)).await;

    let mut by_key: std::collections::HashMap<String, Vec<Value>> = Default::default();
    while let Ok(change) = rx.try_recv() {
        if let Change::Slice(changed) = change
            && TOGETHER_UI_KEYS.contains(&changed.key.as_ref())
        {
            by_key
                .entry(changed.key.to_string())
                .or_default()
                .push((*changed.value).clone());
        }
    }
    assert!(
        !by_key.is_empty(),
        "showing window must publish changed ui.together_* slices"
    );
    for (key, vals) in &by_key {
        assert!(
            vals.windows(2).all(|w| w[0] != w[1]),
            "consecutive equal publishes on {key}: {vals:?}"
        );
    }
}
