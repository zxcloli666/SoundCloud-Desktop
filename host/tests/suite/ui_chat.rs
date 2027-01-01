use crate::chat_support as support;
use crate::common;

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use sc_app::Change;
use sc_auth::Auth;
use sc_chat::testkit::fixtures::device as device_json;
use sc_chat::testkit::{DEVICE, ME, PEER, START_MS};
use sc_chat::{DEVICE_AGE_RULE_MS, DeviceId};
use sc_chat_app::{BADGE_KEY, Chat, ChatBadge, STATUS_KEY};
use scd_host::{
    UI_CHAT_BADGE_KEY, UI_CHAT_DEVICES_KEY, UI_CHAT_DOCK_KEY, UI_CHAT_LIST_KEY, UI_CHAT_MODALS_KEY,
    UI_CHAT_SHELL_KEY,
};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use support::feed::{entry_of, post_from};
use support::{INC, Stack, TOKEN, conv, user};
use tokio::sync::broadcast::Receiver;

async fn settle() {
    tokio::time::sleep(Duration::from_millis(90)).await;
}

fn collect_chat_ui(bus: &mut Receiver<Change>) -> Vec<String> {
    let mut out = Vec::new();
    while let Ok(change) = bus.try_recv() {
        if let Change::Slice(slice) = change
            && slice.key.starts_with("ui.chat_")
        {
            out.push(slice.key.to_string());
        }
    }
    out
}

async fn until<T: DeserializeOwned + std::fmt::Debug>(
    fixture: &common::Fixture,
    key: &str,
    done: impl Fn(&T) -> bool,
) -> T {
    support::until_slice(fixture.host.app().store(), key, done).await
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ui_chat_hidden_publishes_zero_slices_and_rebuilds_badge_on_show() {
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

    let app = fixture.host.app();
    let chat = app.state::<Chat>().clone();
    let first = conv(1);
    let id = first.id;
    stack.script(&chat, vec![first], vec![user(PEER, "Peer")]);

    fixture.host.set_surface("main", false);
    settle().await;
    let mut bus = app.store().bus().subscribe();

    app.state::<Auth>().set_session(TOKEN).await.unwrap();
    until::<Value>(&fixture, STATUS_KEY, |s| s["phase"] == "ready").await;

    stack.origin.feed.offer(sc_chat::testkit::fixtures::answer(
        2,
        INC,
        vec![entry_of(
            id,
            3,
            vec![post_from(id, 3, PEER, "hello hidden")],
        )],
    ));
    chat.runtime().kick();
    stack.origin.feed.applied("hidden msg applied").await;

    let badge = until::<ChatBadge>(&fixture, BADGE_KEY, |b| b.count == 1).await;
    assert_eq!(badge.label.as_deref(), Some("1"));
    settle().await;
    assert!(
        collect_chat_ui(&mut bus).is_empty(),
        "hidden window must publish 0 ui.chat_* slices"
    );

    fixture.host.set_surface("main", true);
    until::<Value>(&fixture, UI_CHAT_SHELL_KEY, |s| s["shown"] == true).await;
    until::<Value>(&fixture, UI_CHAT_LIST_KEY, |s| {
        s["ids"] == json!([id.to_string()])
    })
    .await;
    let shown = collect_chat_ui(&mut bus);
    assert!(shown.contains(&UI_CHAT_SHELL_KEY.to_owned()));
    assert!(shown.contains(&UI_CHAT_BADGE_KEY.to_owned()));
    assert!(shown.contains(&UI_CHAT_LIST_KEY.to_owned()));
    assert_eq!(
        shown
            .iter()
            .filter(|k| k.as_str() == UI_CHAT_BADGE_KEY)
            .count(),
        1
    );
    assert_eq!(
        app.store().get(UI_CHAT_BADGE_KEY).unwrap().value["count"],
        1
    );
    assert_eq!(
        app.store().get(UI_CHAT_SHELL_KEY).unwrap().value["shown"],
        true
    );
    assert_eq!(
        app.store().get(UI_CHAT_LIST_KEY).unwrap().value["ids"],
        json!([id.to_string()])
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ui_chat_devices_modals_and_dock_toggle_work() {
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

    let app = fixture.host.app();
    let chat = app.state::<Chat>().clone();
    let first = conv(2);
    let id = first.id;
    stack.script(&chat, vec![first], vec![user(PEER, "Peer")]);

    let now_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(START_MS);
    let old = now_ms - DEVICE_AGE_RULE_MS - 10_000;
    let young = now_ms - 60_000;
    let dev_cur = device_json(DEVICE, old, true, true);
    let mut dev_wait = device_json(DeviceId::from_u128(0x20), young, false, false);
    dev_wait["name"] = json!("New Phone");
    let mut dev_old = device_json(DeviceId::from_u128(0x30), old, true, false);
    dev_old["name"] = json!("Studio Mac");
    let mut dev_rev = device_json(DeviceId::from_u128(0x40), old, true, false);
    dev_rev["name"] = json!("Old Linux");
    dev_rev["status"] = json!("revoked");
    let devices_body = json!([dev_rev, dev_old, dev_wait, dev_cur]);
    for _ in 0..4 {
        stack
            .server
            .json("GET", "/chat/devices", devices_body.clone());
    }

    fixture.host.set_surface("main", true);
    app.state::<Auth>().set_session(TOKEN).await.unwrap();
    until::<Value>(&fixture, STATUS_KEY, |s| s["phase"] == "ready").await;
    until::<Value>(&fixture, UI_CHAT_LIST_KEY, |l| {
        l["ids"].as_array().is_some_and(|a| !a.is_empty())
    })
    .await;

    app.dispatch("chat.devices_refresh", Value::Null)
        .await
        .unwrap();
    let devs = until::<Value>(&fixture, UI_CHAT_DEVICES_KEY, |d| {
        d["devices"].as_array().is_some_and(|a| a.len() == 4)
    })
    .await;
    let names: Vec<&str> = devs["devices"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["device"]["name"].as_str().unwrap())
        .collect();
    assert_eq!(names[1], "New Phone");
    assert_eq!(names[2], "Studio Mac");
    assert_eq!(names[3], "Old Linux");
    assert_eq!(devs["active_count"], 3);

    let opened = app
        .dispatch("ui.chat_dock_toggle", Value::Null)
        .await
        .unwrap();
    assert_eq!(opened, true);
    until::<Value>(&fixture, UI_CHAT_DOCK_KEY, |d| d["dock_open"] == true).await;

    app.dispatch("ui.chat_open_delete", json!({ "conv": id }))
        .await
        .unwrap();
    let modals = until::<Value>(&fixture, UI_CHAT_MODALS_KEY, |m| {
        !m["delete_target"].is_null()
    })
    .await;
    assert_eq!(modals["delete_target"]["can_delete_for_everyone"], true);

    app.dispatch("ui.close_overlay", Value::Null).await.unwrap();
    until::<Value>(&fixture, UI_CHAT_MODALS_KEY, |m| {
        m["delete_target"].is_null()
    })
    .await;
    assert_eq!(
        app.store().get(UI_CHAT_DOCK_KEY).unwrap().value["dock_open"],
        true
    );

    app.dispatch("ui.close_overlay", Value::Null).await.unwrap();
    until::<Value>(&fixture, UI_CHAT_DOCK_KEY, |d| d["dock_open"] == false).await;

    assert_eq!(app.store().get(STATUS_KEY).unwrap().value["user"], ME);
}
