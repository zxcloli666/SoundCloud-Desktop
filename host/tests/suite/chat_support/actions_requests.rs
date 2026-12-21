use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use sc_app::Change;
use sc_auth::Auth;
use sc_chat::testkit::{PEER, Step};
use sc_chat::{ConversationSummary, MemberState};
use sc_chat_app::STATUS_KEY;
use scd_host::{UI_CHAT_DOCK_KEY, UI_CHAT_LIST_KEY, UI_CHAT_SHELL_KEY, UI_TOASTS_KEY};
use serde_json::{Value, json};

use super::{call, start_chat, until};
use crate::chat_support::{TOKEN, conv, user};

fn req_conv(n: u128, peer_id: &str, name: &str) -> ConversationSummary {
    let mut c = conv(n);
    c.peer = Some(user(peer_id, name));
    c.state = MemberState::Invited;
    c.accepted = false;
    c.unread = 1;
    c
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn ui_chat_request_actions_and_news_act_state() {
    let (r1, r2, r3) = (
        req_conv(21, PEER, "Peer One"),
        req_conv(22, "u-peer-2", "Peer Two"),
        req_conv(23, "u-peer-3", "Peer Three"),
    );
    let (id1, id2, id3) = (r1.id, r2.id, r3.id);
    let users = vec![
        user(PEER, "Peer One"),
        user("u-peer-2", "Peer Two"),
        user("u-peer-3", "Peer Three"),
    ];
    let (stack, fixture) = start_chat(vec![r1, r2, r3], users).await;
    let app = fixture.host.app();
    fixture.host.set_surface("main", true);
    app.state::<Auth>().set_session(TOKEN).await.unwrap();
    let status = until::<Value>(&fixture, STATUS_KEY, |s| {
        s["phase"] == "ready" && s["user"].is_string()
    })
    .await;
    until::<Value>(&fixture, scd_chat::DOCK_KEY, |d| {
        d["owner"] == status["user"]
    })
    .await;
    until::<Value>(&fixture, UI_CHAT_LIST_KEY, |l| {
        l["requests"].as_array().is_some_and(|a| a.len() == 3)
    })
    .await;

    call(&fixture, "chat.dock_tabs", json!({ "tabs": [id1, id2] })).await;
    until::<Value>(&fixture, UI_CHAT_DOCK_KEY, |d| {
        d["tabs"].as_array().is_some_and(|a| a.len() == 2)
    })
    .await;

    stack.server.on(
        "PUT",
        &format!("/chat/blocks/{PEER}"),
        Step::Empty(204, Vec::new()),
    );
    stack.server.on(
        "POST",
        &format!("/chat/conversations/{id1}/decline"),
        Step::Empty(204, Vec::new()),
    );
    let closed_ok = call(
        &fixture,
        "ui.chat_request_act",
        json!({ "conv": id1, "action": "block" }),
    )
    .await;
    assert_eq!(closed_ok, json!(true));
    let dock1 = until::<Value>(&fixture, UI_CHAT_DOCK_KEY, |d| {
        d["tabs"]
            .as_array()
            .is_some_and(|a| !a.iter().any(|v| v == &json!(id1.to_string())))
    })
    .await;
    assert!(
        dock1["tabs"]
            .as_array()
            .unwrap()
            .contains(&json!(id2.to_string()))
    );

    stack
        .server
        .on("PUT", "/chat/blocks/u-peer-2", Step::Empty(204, Vec::new()));
    stack.server.on(
        "POST",
        &format!("/chat/conversations/{id2}/decline"),
        Step::Json(503, json!({ "error": "unavailable" })),
    );
    let closed_fail = call(
        &fixture,
        "ui.chat_request_act",
        json!({ "conv": id2, "action": "block" }),
    )
    .await;
    assert_eq!(closed_fail, json!(false));
    let dock2 = app.store().get(UI_CHAT_DOCK_KEY).unwrap().value.clone();
    assert!(
        dock2["tabs"]
            .as_array()
            .unwrap()
            .contains(&json!(id2.to_string()))
    );
    let toasts = until::<Value>(&fixture, UI_TOASTS_KEY, |t| {
        t.as_array().is_some_and(|a| {
            a.iter().any(|x| {
                x["tone"] == "bad"
                    && x["key"]
                        .as_str()
                        .is_some_and(|k| k.starts_with("chat.error."))
            })
        })
    })
    .await;
    assert!(!toasts.as_array().unwrap().is_empty());

    let (enter_tx, enter_rx) = std::sync::mpsc::channel();
    let (release_tx, release_rx) = std::sync::mpsc::channel();
    let enter_tx = Mutex::new(enter_tx);
    let release_rx = Mutex::new(release_rx);
    let hits = Arc::new(AtomicUsize::new(0));
    let hits_step = hits.clone();
    stack.server.on(
        "POST",
        &format!("/chat/conversations/{id3}/decline"),
        Step::Run(
            Box::new(move || {
                hits_step.fetch_add(1, Ordering::SeqCst);
                let _ = enter_tx.lock().unwrap().send(());
                let _ = release_rx
                    .lock()
                    .unwrap()
                    .recv_timeout(Duration::from_secs(5));
            }),
            Box::new(Step::Empty(204, Vec::new())),
        ),
    );
    let app_bg = app.clone();
    let first = tokio::spawn(async move {
        app_bg
            .dispatch(
                "ui.chat_request_act",
                json!({ "conv": id3, "action": "decline" }),
            )
            .await
            .unwrap()
    });
    tokio::task::spawn_blocking(move || enter_rx.recv_timeout(Duration::from_secs(5)).unwrap())
        .await
        .unwrap();
    until::<Value>(&fixture, UI_CHAT_LIST_KEY, |l| {
        l["busy_requests"]
            .as_array()
            .is_some_and(|a| a.contains(&json!(id3.to_string())))
    })
    .await;
    let second = call(
        &fixture,
        "ui.chat_request_act",
        json!({ "conv": id3, "action": "decline" }),
    )
    .await;
    assert_eq!(second, json!(false));
    let _ = release_tx.send(());
    assert_eq!(first.await.unwrap(), json!(true));
    assert_eq!(hits.load(Ordering::SeqCst), 1);
    until::<Value>(&fixture, UI_CHAT_LIST_KEY, |l| {
        l["busy_requests"].as_array().is_some_and(Vec::is_empty)
    })
    .await;

    let mut shell_bus = app.store().bus().subscribe();
    call(
        &fixture,
        "ui.chat_news_act",
        json!({ "item_id": "missing-item", "action_id": "act-1" }),
    )
    .await;
    let mut saw_busy = false;
    while let Ok(change) = shell_bus.try_recv() {
        if let Change::Slice(slice) = change
            && slice.key.as_ref() == UI_CHAT_SHELL_KEY
            && slice.value["news_busy_item"] == "missing-item"
            && slice.value["news_busy_action"] == "act-1"
        {
            saw_busy = true;
        }
    }
    assert!(
        saw_busy,
        "news action must publish busy id on ui.chat_shell"
    );
    let shell_after = app.store().get(UI_CHAT_SHELL_KEY).unwrap().value.clone();
    assert!(shell_after["news_busy_item"].is_null() && shell_after["news_busy_action"].is_null());
    until::<Value>(&fixture, UI_TOASTS_KEY, |t| {
        t.as_array().is_some_and(|a| {
            a.iter()
                .any(|x| x["tone"] == "bad" && x["key"] == "chat.news_act_failed")
        })
    })
    .await;
}
