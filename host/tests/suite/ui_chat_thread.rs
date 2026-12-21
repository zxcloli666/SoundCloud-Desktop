use crate::chat_support as support;
use crate::common;

use std::time::Duration;

use sc_app::Change;
use sc_auth::Auth;
use sc_chat::testkit::fixtures::view;
use sc_chat::testkit::{ME, PEER, START_MS};
use sc_chat_app::{Chat, PUBLIC_KEY, STATUS_KEY};
use scd_host::{
    UI_CHAT_DOCK_KEY, UI_CHAT_LIST_KEY, UI_CHAT_MODALS_KEY, UI_CHAT_PUBLIC_LOG_KEY,
    UI_CHAT_SHARE_KEY, UI_CHAT_THREAD_CLOCK_KEY, UI_CHAT_THREAD_MODALS_KEY, UI_TOASTS_KEY,
};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use support::feed::{entry_of, post_from};
use support::{INC, Stack, TOKEN, conv, user};
use tokio::sync::broadcast::Receiver;
use uuid::Uuid;

async fn settle() {
    tokio::time::sleep(Duration::from_millis(90)).await;
}

fn collect_thread_ui(bus: &mut Receiver<Change>) -> Vec<String> {
    let mut out = Vec::new();
    while let Ok(change) = bus.try_recv() {
        if let Change::Slice(slice) = change
            && (slice.key.starts_with("ui.chat_thread_")
                || slice.key.starts_with("ui.chat_share")
                || slice.key.starts_with("ui.chat_public_log")
                || slice.key.starts_with("chat_thread:")
                || slice.key.starts_with("chat_msg:"))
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

async fn start_chat_fixture() -> (Stack, common::Fixture, Uuid) {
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
    let clock = app.store().get(UI_CHAT_THREAD_CLOCK_KEY).unwrap().value;
    assert!(!clock["today_key"].as_str().unwrap_or("").is_empty());
    assert!(!clock["yesterday_key"].as_str().unwrap_or("").is_empty());
    assert!(clock["this_year"].as_i64().unwrap_or(0) >= 2024);
    let first = conv(1);
    let id = first.id;
    let chat = app.state::<Chat>().clone();
    stack.script(&chat, vec![first], vec![user(PEER, "Peer")]);
    (stack, fixture, id)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ui_chat_thread_hidden_publishes_zero_and_matches_rows_on_show() {
    let (stack, fixture, id) = start_chat_fixture().await;
    let app = fixture.host.app();
    let chat = app.state::<Chat>().clone();

    fixture.host.set_surface("main", true);
    app.state::<Auth>().set_session(TOKEN).await.unwrap();
    until::<Value>(&fixture, STATUS_KEY, |s| s["phase"] == "ready").await;

    stack.origin.feed.offer(sc_chat::testkit::fixtures::answer(
        2,
        INC,
        vec![entry_of(
            id,
            3,
            vec![post_from(id, 2, PEER, "one"), post_from(id, 3, PEER, "two")],
        )],
    ));
    chat.runtime().kick();
    stack.origin.feed.applied("initial msgs").await;

    app.dispatch("chat.open", json!({ "conv": id }))
        .await
        .unwrap();
    let thread_key = format!("chat_thread:{id}");
    until::<Value>(&fixture, &thread_key, |t| t["load"] == "ready").await;

    fixture.host.set_surface("main", false);
    settle().await;
    let mut bus = app.store().bus().subscribe();

    stack.origin.feed.offer(sc_chat::testkit::fixtures::answer(
        3,
        INC,
        vec![entry_of(
            id,
            5,
            vec![
                post_from(id, 4, PEER, "hidden 4"),
                post_from(id, 5, PEER, "hidden 5"),
            ],
        )],
    ));
    chat.runtime().kick();
    stack.origin.feed.applied("hidden msgs").await;
    settle().await;

    assert!(
        collect_thread_ui(&mut bus).is_empty(),
        "hidden window must publish 0 thread slices"
    );

    fixture.host.set_surface("main", true);
    let shown = until::<Value>(&fixture, &thread_key, |t| {
        t["rows"].as_array().is_some_and(|r| r.len() >= 5)
    })
    .await;
    let msg_count = shown["rows"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r.as_str().is_some_and(|s| s.starts_with("msg:")))
        .count();
    assert_eq!(msg_count, 4);
    let published = collect_thread_ui(&mut bus);
    assert_eq!(
        published
            .iter()
            .filter(|k| k.as_str() == thread_key)
            .count(),
        1
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ui_chat_thread_escape_chain_share_and_public_toasts_work() {
    let (stack, fixture, id) = start_chat_fixture().await;
    let app = fixture.host.app();

    fixture.host.set_surface("main", true);
    app.state::<Auth>().set_session(TOKEN).await.unwrap();
    until::<Value>(&fixture, STATUS_KEY, |s| s["phase"] == "ready").await;
    until::<Value>(&fixture, UI_CHAT_LIST_KEY, |l| {
        l["ids"].as_array().is_some_and(|a| !a.is_empty())
    })
    .await;

    app.dispatch("ui.chat_dock_toggle", Value::Null)
        .await
        .unwrap();
    until::<Value>(&fixture, UI_CHAT_DOCK_KEY, |d| d["dock_open"] == true).await;
    app.dispatch("ui.chat_open_delete", json!({ "conv": id }))
        .await
        .unwrap();
    app.dispatch("ui.chat_info_open", json!({ "conv": id, "tab": "tracks" }))
        .await
        .unwrap();
    app.dispatch(
        "ui.chat_link_open",
        json!({ "url": "https://bandcamp.com/album" }),
    )
    .await
    .unwrap();

    let modals = until::<Value>(&fixture, UI_CHAT_THREAD_MODALS_KEY, |m| {
        !m["link_confirm"].is_null() && !m["info"].is_null()
    })
    .await;
    assert_eq!(modals["info"]["ttl_options"].as_array().unwrap().len(), 4);
    assert_eq!(
        modals["info"]["slow_mode_options"]
            .as_array()
            .unwrap()
            .len(),
        6
    );
    assert_eq!(modals["public_mute_options"].as_array().unwrap().len(), 3);
    assert_eq!(modals["quick_emojis"].as_array().unwrap().len(), 7);
    for (ok, key) in [
        (true, "chat.invite.copied"),
        (false, "chat.invite.copy_failed"),
    ] {
        app.dispatch("ui.chat_invite_copy_done", json!({ "ok": ok }))
            .await
            .unwrap();
        until::<Vec<Value>>(&fixture, UI_TOASTS_KEY, |l| {
            l.iter().any(|t| t["key"] == key)
        })
        .await;
    }

    app.dispatch("ui.close_overlay", Value::Null).await.unwrap();
    until::<Value>(&fixture, UI_CHAT_THREAD_MODALS_KEY, |m| {
        m["link_confirm"].is_null() && !m["info"].is_null()
    })
    .await;

    app.dispatch("ui.close_overlay", Value::Null).await.unwrap();
    until::<Value>(&fixture, UI_CHAT_THREAD_MODALS_KEY, |m| m["info"].is_null()).await;
    assert!(!app.store().get(UI_CHAT_MODALS_KEY).unwrap().value["delete_target"].is_null());

    app.dispatch("ui.close_overlay", Value::Null).await.unwrap();
    until::<Value>(&fixture, UI_CHAT_MODALS_KEY, |m| {
        m["delete_target"].is_null()
    })
    .await;

    let embed = json!({
        "kind": "track",
        "urn": "soundcloud:tracks:7",
        "permalink": "https://soundcloud.com/loli/night-drive",
        "secretToken": null,
        "title": "Night Drive",
        "artist": "loli",
        "artworkUrl": null,
        "durationMs": 180000,
        "access": "playable",
        "atMs": null,
        "tracks": [],
        "room": null
    });
    app.dispatch("ui.chat_share_open_embed", json!({ "embed": embed }))
        .await
        .unwrap();
    until::<Value>(&fixture, UI_CHAT_SHARE_KEY, |s| s["open"] == true).await;
    app.dispatch("ui.chat_share_toggle", json!({ "conv": id.to_string() }))
        .await
        .unwrap();
    stack.server.json(
        "POST",
        &format!("/chat/conversations/{id}/messages"),
        json!({ "seq": 9, "ts": START_MS + 9000, "expires_at": null }),
    );
    app.dispatch("ui.chat_share_send", json!({ "comment": "check this" }))
        .await
        .unwrap();
    until::<Value>(&fixture, UI_CHAT_SHARE_KEY, |s| s["open"] == false).await;
    let toasts = until::<Vec<Value>>(&fixture, UI_TOASTS_KEY, |list| {
        list.iter().any(|t| t["key"] == "chat.share.sent")
    })
    .await;
    assert!(toasts.iter().any(|t| t["key"] == "chat.share.sent"));

    let pub_id = Uuid::from_u128(0x9a);
    let mut pub_view = view(pub_id, 0);
    pub_view["kind"] = json!("public");
    pub_view["peer"] = Value::Null;
    pub_view["me"]["role"] = json!("owner");
    stack.server.json(
        "POST",
        "/chat/public/open",
        json!({ "conversation": pub_view, "online": 9, "mute": null, "newcomer": null }),
    );
    stack.server.json(
        "GET",
        "/chat/public/log",
        json!({
            "entries": [{
                "id": Uuid::from_u128(0x88),
                "by": ME,
                "action": "mute",
                "target": format!("user:{PEER}"),
                "detail": { "seconds": 600, "until": START_MS + 900_000_000 },
                "ts": START_MS
            }],
            "next": null
        }),
    );
    app.dispatch("chat.public_open", Value::Null).await.unwrap();
    until::<Value>(&fixture, PUBLIC_KEY, |p| p["id"] == json!(pub_id)).await;
    app.dispatch("ui.chat_public_log_open", Value::Null)
        .await
        .unwrap();
    let log = until::<Value>(&fixture, UI_CHAT_PUBLIC_LOG_KEY, |l| {
        l["entries"].as_array().is_some_and(|e| e.len() == 1)
    })
    .await;
    assert_eq!(log["entries"][0]["can_lift"], true);
}
