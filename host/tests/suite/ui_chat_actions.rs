#[path = "chat_support/actions_requests.rs"]
mod actions_requests;
use crate::chat_support as support;
use crate::common;

use std::time::{SystemTime, UNIX_EPOCH};

use sc_app::{Change, WindowState};
use sc_auth::Auth;
use sc_chat::testkit::fixtures::device as device_json;
use sc_chat::testkit::{DEVICE, ME, PEER, START_MS, Step};
use sc_chat::{ConversationSummary, DEVICE_AGE_RULE_MS, DeviceId, UserRef};
use sc_chat_app::{Chat, STATUS_KEY, TOASTS_KEY};
use scd_host::{
    UI_CHAT_DEVICES_KEY, UI_CHAT_LIST_KEY, UI_CHAT_MODALS_KEY, UI_CHAT_RELOGIN_KEY,
    UI_CHAT_TIME_FAMILY, UI_CHAT_TOASTS_KEY,
};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use support::feed::{entry_of, post_from};
use support::{INC, Stack, TOKEN, conv, until_slice, user};

pub(crate) async fn call(fixture: &common::Fixture, method: &str, arg: Value) -> Value {
    fixture.host.app().dispatch(method, arg).await.unwrap()
}

async fn toggle(fixture: &common::Fixture, id: &str, name: &str) {
    call(
        fixture,
        "ui.chat_new_toggle",
        json!({ "user": user(id, name) }),
    )
    .await;
}

pub(crate) async fn until<T: DeserializeOwned + std::fmt::Debug>(
    fixture: &common::Fixture,
    key: &str,
    done: impl Fn(&T) -> bool,
) -> T {
    until_slice(fixture.host.app().store(), key, done).await
}

fn picked_len(m: &Value) -> usize {
    m["new_chat"]["picked"].as_array().map_or(0, Vec::len)
}

pub(crate) async fn start_chat(
    convs: Vec<ConversationSummary>,
    users: Vec<UserRef>,
) -> (Stack, common::Fixture) {
    let stack = Stack::start().await;
    let (origin, pin) = (stack.origin.base.clone(), stack.origin.pin());
    let fixture = common::start_custom(
        |_| {},
        move |setup| {
            setup.chat.origin = Some(origin);
            setup.chat.pin = Some(pin);
        },
    )
    .await;
    let chat = fixture.host.app().state::<Chat>().clone();
    stack.script(&chat, convs, users);
    (stack, fixture)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ui_chat_new_chat_draft_rules_and_error_state() {
    let (stack, fixture) = start_chat(vec![conv(1)], vec![user(PEER, "Peer")]).await;
    let app = fixture.host.app();
    fixture.host.set_surface("main", true);
    app.state::<Auth>().set_session(TOKEN).await.unwrap();
    until::<Value>(&fixture, STATUS_KEY, |s| s["phase"] == "ready").await;

    call(&fixture, "ui.chat_open_new", Value::Null).await;
    let modals = until::<Value>(&fixture, UI_CHAT_MODALS_KEY, |m| {
        m["new_chat"]["open"] == true
    })
    .await;
    assert_eq!(modals["new_chat"]["can_submit"], false);

    toggle(&fixture, ME, "Me").await;
    assert_eq!(
        picked_len(&app.store().get(UI_CHAT_MODALS_KEY).unwrap().value),
        0
    );

    toggle(&fixture, PEER, "Peer").await;
    let one = until::<Value>(&fixture, UI_CHAT_MODALS_KEY, |m| picked_len(m) == 1).await;
    assert_eq!(one["new_chat"]["is_group"], false);
    assert_eq!(one["new_chat"]["can_submit"], true);

    toggle(&fixture, "u-extra-1", "Extra One").await;
    let two = until::<Value>(&fixture, UI_CHAT_MODALS_KEY, |m| picked_len(m) == 2).await;
    assert_eq!(two["new_chat"]["is_group"], true);

    toggle(&fixture, PEER, "Peer").await;
    let removed = until::<Value>(&fixture, UI_CHAT_MODALS_KEY, |m| picked_len(m) == 1).await;
    assert_eq!(removed["new_chat"]["is_group"], false);

    for idx in 2..=199 {
        let uid = format!("u-extra-{idx}");
        toggle(&fixture, &uid, &uid).await;
    }
    let full = until::<Value>(&fixture, UI_CHAT_MODALS_KEY, |m| {
        m["new_chat"]["full"] == true
    })
    .await;
    assert_eq!(picked_len(&full), 199);

    toggle(&fixture, "u-overflow", "Overflow").await;
    assert_eq!(
        picked_len(&app.store().get(UI_CHAT_MODALS_KEY).unwrap().value),
        199
    );

    stack.server.on(
        "POST",
        "/chat/conversations",
        Step::Json(503, json!({ "error": "unavailable" })),
    );
    call(&fixture, "ui.chat_new_create", json!({ "title": "Studio" })).await;
    let failed = until::<Value>(&fixture, UI_CHAT_MODALS_KEY, |m| {
        !m["new_chat"]["error"].is_null() && m["new_chat"]["busy"] == false
    })
    .await;
    assert_eq!(failed["new_chat"]["open"], true);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ui_chat_alert_auto_close_action_states_and_row_time_family() {
    let (c1, c2) = (conv(11), conv(12));
    let (id1, id2) = (c1.id, c2.id);
    let (stack, fixture) = start_chat(vec![c1, c2], vec![user(PEER, "Peer")]).await;
    let app = fixture.host.app();
    let chat = app.state::<Chat>().clone();

    let now_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(START_MS);
    let old = now_ms - DEVICE_AGE_RULE_MS - 10_000;
    let young = now_ms - 60_000;
    let dev_cur = device_json(DEVICE, old, true, true);
    let wait_id = DeviceId::from_u128(0x21);
    let mut dev_wait = device_json(wait_id, young, false, false);
    dev_wait["name"] = json!("Fresh Laptop");
    let mut dev_unlocked = device_json(wait_id, young, true, false);
    dev_unlocked["name"] = json!("Fresh Laptop");
    for _ in 0..3 {
        stack
            .server
            .json("GET", "/chat/devices", json!([dev_cur, dev_wait]));
    }

    fixture.host.set_surface("main", true);
    app.state::<Auth>().set_session(TOKEN).await.unwrap();
    until::<Value>(&fixture, STATUS_KEY, |s| s["phase"] == "ready").await;
    until::<Value>(&fixture, UI_CHAT_LIST_KEY, |l| {
        l["ids"].as_array().is_some_and(|a| a.len() == 2)
    })
    .await;
    let with_alert = until::<Value>(&fixture, UI_CHAT_DEVICES_KEY, |d| !d["alert"].is_null()).await;
    assert_eq!(with_alert["alert"]["device"]["name"], "Fresh Laptop");

    stack.server.on(
        "POST",
        &format!("/chat/devices/{wait_id}/confirm"),
        Step::Empty(204, Vec::new()),
    );
    stack
        .server
        .json("GET", "/chat/devices", json!([dev_cur, dev_unlocked]));
    call(
        &fixture,
        "ui.chat_alert_act",
        json!({ "id": wait_id.to_string(), "kind": "confirm" }),
    )
    .await;
    until::<Value>(&fixture, UI_CHAT_DEVICES_KEY, |d| {
        d["alert"]["outcome"] == "confirmed"
    })
    .await;
    until::<Value>(&fixture, UI_CHAT_DEVICES_KEY, |d| d["alert"].is_null()).await;

    for _ in 0..3 {
        stack
            .server
            .on("GET", "/chat/devices", Step::Json(503, json!({})));
    }
    for _ in 0..4 {
        call(&fixture, "ui.chat_devices_refresh", Value::Null).await;
        if app
            .store()
            .get(UI_CHAT_DEVICES_KEY)
            .is_some_and(|s| s.value["load_failed"] == true)
        {
            break;
        }
    }
    until::<Value>(&fixture, UI_CHAT_DEVICES_KEY, |d| d["load_failed"] == true).await;

    let (time_key_1, time_key_2) = (
        format!("{UI_CHAT_TIME_FAMILY}{id1}"),
        format!("{UI_CHAT_TIME_FAMILY}{id2}"),
    );
    stack.origin.feed.offer(sc_chat::testkit::fixtures::answer(
        2,
        INC,
        vec![entry_of(id2, 3, vec![post_from(id2, 3, PEER, "init 2")])],
    ));
    chat.runtime().kick();
    stack.origin.feed.applied("init 2").await;
    let t2 = until::<Value>(&fixture, &time_key_2, |v| v["at"].as_i64().unwrap_or(0) > 0).await;
    assert!(t2["kind"].as_str().is_some());

    fixture.host.set_window(WindowState {
        visible: true,
        focused: true,
        fullscreen: false,
    });
    let mut bus = app.store().bus().subscribe();
    stack.origin.feed.offer(sc_chat::testkit::fixtures::answer(
        3,
        INC,
        vec![entry_of(id1, 3, vec![post_from(id1, 3, PEER, "fresh")])],
    ));
    chat.runtime().kick();
    stack.origin.feed.applied("row time update").await;
    let t1 = until::<Value>(&fixture, &time_key_1, |v| v["at"].as_i64().unwrap_or(0) > 0).await;
    assert!(t1["kind"].as_str().is_some());
    until::<Value>(&fixture, TOASTS_KEY, |list| {
        list.as_array().is_some_and(|a| !a.is_empty())
    })
    .await;
    let mut touched_2 = false;
    while let Ok(change) = bus.try_recv() {
        if let Change::Slice(slice) = change
            && slice.key.as_ref() == time_key_2
        {
            touched_2 = true;
        }
    }
    assert!(!touched_2, "untouched row time must not republish");

    call(&fixture, "ui.chat_reset_open", Value::Null).await;
    until::<Value>(&fixture, UI_CHAT_RELOGIN_KEY, |r| {
        r["keychain"]["reset_open"] == true
    })
    .await;
    call(&fixture, "ui.close_overlay", Value::Null).await;
    until::<Value>(&fixture, UI_CHAT_RELOGIN_KEY, |r| {
        r["keychain"]["reset_open"] == false
    })
    .await;

    call(&fixture, "ui.chat_toast_reply_open", json!({ "conv": id1 })).await;
    until::<Value>(&fixture, UI_CHAT_TOASTS_KEY, |s| {
        s["replying_conv"] == id1.to_string()
    })
    .await;
    call(
        &fixture,
        "ui.chat_toast_reply_cancel",
        json!({ "conv": id1 }),
    )
    .await;
    until::<Value>(&fixture, UI_CHAT_TOASTS_KEY, |s| {
        s["replying_conv"].is_null()
    })
    .await;
}
