use crate::chat_support as support;
use crate::common;

use std::sync::atomic::Ordering;
use std::time::Duration;

use sc_auth::Auth;
use sc_chat::ConvId;
use sc_chat::testkit::PEER;
use sc_chat_app::{Chat, STATUS_KEY};
use scd_host::{
    UI_CHAT_MEDIA_OVERLAYS_KEY, UI_CHAT_STORAGE_ITEMS_KEY, UI_CHAT_STORAGE_METER_KEY,
    UI_CHAT_STORAGE_PICK_FAMILY, UI_CHAT_STORAGE_SUMMARY_KEY, UI_CHAT_UPLOAD_INDEX_KEY,
    UI_TOASTS_KEY,
};
use serde_json::{Value, json};
use support::feed::{client, entry_of};
use support::media::{
    HoldBucket, QUOTA, attach_raw, collect_keys, commit_answer, is_media_key, photo_post,
    reserve_answer, storage_items_json, storage_usage_json, test_png,
};
use support::{INC, Stack, TOKEN, conv, user};
use uuid::Uuid;

async fn until(f: &common::Fixture, key: &str, done: impl Fn(&Value) -> bool) -> Value {
    support::until_slice(f.host.app().store(), key, done).await
}

async fn call(f: &common::Fixture, method: &str, arg: Value) {
    f.host.app().dispatch(method, arg).await.unwrap();
}

async fn start_ready() -> (Stack, common::Fixture, ConvId) {
    let stack = Stack::start().await;
    let (origin, pin) = (stack.origin.base.clone(), stack.origin.pin());
    let f = common::start_custom(
        |_| {},
        move |setup| {
            setup.chat.origin = Some(origin);
            setup.chat.pin = Some(pin);
        },
    )
    .await;
    let app = f.host.app();
    let first = conv(1);
    let id = first.id;
    let chat = app.state::<Chat>().clone();
    stack.script(&chat, vec![first], vec![user(PEER, "Peer")]);
    f.host.set_surface("main", true);
    app.state::<Auth>().set_session(TOKEN).await.unwrap();
    until(&f, STATUS_KEY, |s| s["phase"] == "ready").await;
    (stack, f, id)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ui_chat_media_storage_selection_delete_undo_and_escape() {
    let (stack, f, cid) = start_ready().await;
    let app = f.host.app();
    let usage = storage_usage_json(cid, 60);
    stack.server.json("GET", "/chat/media/usage", usage.clone());
    stack.server.json("GET", "/chat/media/usage", usage);
    stack
        .server
        .json("GET", "/chat/media/mine", storage_items_json(cid, 60));

    call(&f, "ui.chat_storage_mount", Value::Null).await;
    until(&f, UI_CHAT_STORAGE_ITEMS_KEY, |v| {
        v["items"].as_array().is_some_and(|a| a.len() == 60)
    })
    .await;
    let meter = until(&f, UI_CHAT_STORAGE_METER_KEY, |m| m["files"] == 60).await;
    assert_eq!(meter["enabled"], true);

    let fifty: Vec<Uuid> = (1..=50u128).map(|n| Uuid::from_u128(0x5200 + n)).collect();
    let mut bus = app.store().bus().subscribe();
    call(
        &f,
        "ui.chat_storage_pick_batch",
        json!({ "ids": fifty, "replace": true }),
    )
    .await;
    let keys = collect_keys(&mut bus);
    let pick_count = keys
        .iter()
        .filter(|k| k.starts_with(UI_CHAT_STORAGE_PICK_FAMILY))
        .count();
    assert_eq!(pick_count, 50);
    assert!(!keys.iter().any(|k| k == UI_CHAT_STORAGE_ITEMS_KEY));
    let summary = until(&f, UI_CHAT_STORAGE_SUMMARY_KEY, |s| {
        s["selected_count"] == 50
    })
    .await;
    assert_eq!(summary["selecting"], true);
    assert_eq!(summary["usage_expanded"], false);
    assert_eq!(summary["usage_hidden_count"], 0);
    call(&f, "ui.chat_storage_usage_toggle", Value::Null).await;

    call(&f, "ui.chat_storage_delete_open", json!({ "ids": [] })).await;
    let ov = until(&f, UI_CHAT_MEDIA_OVERLAYS_KEY, |o| {
        o["delete_confirm"]["count"] == 50
    })
    .await;
    assert_eq!(ov["delete_confirm"]["thumbs"].as_array().unwrap().len(), 4);
    assert_eq!(ov["delete_confirm"]["chat_reach"], 1);

    call(&f, "ui.close_overlay", Value::Null).await;
    until(&f, UI_CHAT_MEDIA_OVERLAYS_KEY, |o| {
        o["delete_confirm"].is_null()
    })
    .await;
    call(&f, "ui.close_overlay", Value::Null).await;
    until(&f, UI_CHAT_STORAGE_SUMMARY_KEY, |s| {
        s["selected_count"] == 0
    })
    .await;

    let two = vec![Uuid::from_u128(0x5201), Uuid::from_u128(0x5202)];
    call(&f, "ui.chat_storage_delete_open", json!({ "ids": two })).await;
    stack.server.json(
        "POST",
        "/chat/media/delete",
        json!({ "deleted": 2, "freed": 6_000, "used": 3_654_000, "quota": QUOTA }),
    );
    call(&f, "ui.chat_storage_delete_confirm", Value::Null).await;
    until(&f, UI_CHAT_STORAGE_SUMMARY_KEY, |s| s["undo"]["count"] == 2).await;

    stack.server.json(
        "POST",
        "/chat/media/restore",
        json!({ "restored": 2, "missed": 0, "used": 3_660_000, "quota": QUOTA }),
    );
    call(&f, "ui.chat_storage_undo_restore", Value::Null).await;
    until(&f, UI_CHAT_STORAGE_SUMMARY_KEY, |s| {
        s["outcome"]["kind"] == "restored"
    })
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ui_chat_media_viewer_gallery_and_escape_order() {
    let (stack, f, cid) = start_ready().await;
    let app = f.host.app();
    let chat = app.state::<Chat>().clone();
    let (p1, p2) = (Uuid::from_u128(0x8101), Uuid::from_u128(0x8102));
    stack.origin.feed.offer(sc_chat::testkit::fixtures::answer(
        2,
        INC,
        vec![entry_of(
            cid,
            3,
            vec![photo_post(cid, 2, p1), photo_post(cid, 3, p2)],
        )],
    ));
    chat.runtime().kick();
    stack.origin.feed.applied("photos delivered").await;

    call(&f, "chat.open", json!({ "conv": cid })).await;
    until(&f, &format!("chat_thread:{cid}"), |t| t["load"] == "ready").await;
    let msg = until(&f, &format!("chat_msg:{cid}:{}", client(2)), |m| {
        m["album"]["tiles"].as_array().is_some_and(|t| t.len() == 1)
    })
    .await;
    assert!(msg["album"]["width"].as_u64().unwrap() > 0);

    call(
        &f,
        "ui.chat_viewer_open_bubble",
        json!({ "conv": cid, "client_id": client(2), "index": 0 }),
    )
    .await;
    until(&f, UI_CHAT_MEDIA_OVERLAYS_KEY, |o| {
        o["viewer"]["items"]
            .as_array()
            .is_some_and(|a| a.len() == 2)
            && o["viewer"]["index"] == 0
    })
    .await;

    call(&f, "ui.chat_viewer_step", json!({ "delta": 1 })).await;
    until(&f, UI_CHAT_MEDIA_OVERLAYS_KEY, |o| {
        o["viewer"]["index"] == 1
    })
    .await;
    call(&f, "ui.chat_viewer_zoom", json!({ "zoomed": true })).await;
    until(&f, UI_CHAT_MEDIA_OVERLAYS_KEY, |o| {
        o["viewer"]["zoomed"] == true
    })
    .await;
    call(&f, "ui.close_overlay", Value::Null).await;
    until(&f, UI_CHAT_MEDIA_OVERLAYS_KEY, |o| {
        o["viewer"].is_object() && o["viewer"]["zoomed"] == false
    })
    .await;
    call(&f, "ui.close_overlay", Value::Null).await;
    until(&f, UI_CHAT_MEDIA_OVERLAYS_KEY, |o| o["viewer"].is_null()).await;

    call(
        &f,
        "ui.chat_info_open",
        json!({ "conv": cid, "tab": "gallery" }),
    )
    .await;
    until(&f, &format!("chat_gallery:{cid}"), |g| {
        g["loaded"] == true && g["items"].as_array().is_some_and(|a| a.len() == 2)
    })
    .await;
    call(&f, "ui.chat_info_close", Value::Null).await;
    tokio::time::sleep(Duration::from_millis(60)).await;
    assert!(app.store().get(&format!("chat_gallery:{cid}")).is_none());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ui_chat_media_hidden_upload_zero_publishes_and_drop_toast() {
    let (stack, f, cid) = start_ready().await;
    let app = f.host.app();
    call(&f, "chat.open", json!({ "conv": cid })).await;
    until(&f, &format!("chat_thread:{cid}"), |t| t["load"] == "ready").await;

    let bucket = HoldBucket::start().await;
    let (mid, tid) = (Uuid::from_u128(0x8811), Uuid::from_u128(0x8812));
    stack.server.json(
        "POST",
        "/chat/media/reserve",
        reserve_answer(&bucket, mid, tid),
    );
    stack.server.json(
        "POST",
        &format!("/chat/media/{mid}/commit"),
        commit_answer(mid),
    );
    app.dispatch_bytes("chat.attach_data", attach_raw(cid, "hidden.png"))
        .await
        .unwrap();
    let cid_str = cid.to_string();
    until(&f, UI_CHAT_UPLOAD_INDEX_KEY, |u| {
        u["staged_by_conv"][&cid_str]["total"] == 1
    })
    .await;

    f.host.set_surface("main", false);
    tokio::time::sleep(Duration::from_millis(50)).await;
    let mut bus = app.store().bus().subscribe();
    bucket.hold.store(false, Ordering::SeqCst);
    bucket.release.notify_waiters();
    for _ in 0..80 {
        if bucket.done_puts.load(Ordering::SeqCst) >= 1 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    assert!(bucket.done_puts.load(Ordering::SeqCst) >= 1);
    tokio::time::sleep(Duration::from_millis(120)).await;
    let hidden: Vec<String> = collect_keys(&mut bus)
        .into_iter()
        .filter(|k| is_media_key(k))
        .collect();
    assert!(hidden.is_empty(), "hidden published: {hidden:?}");

    f.host.set_surface("main", true);
    until(&f, UI_CHAT_UPLOAD_INDEX_KEY, |u| {
        u["staged_by_conv"][&cid_str]["done"] == 1
    })
    .await;

    let drop_dir = tempfile::tempdir().unwrap();
    let drop_file = drop_dir.path().join("ui-chat-media-drop-test.png");
    std::fs::write(&drop_file, test_png()).unwrap();
    f.host.drop_paths(vec![drop_file.clone()]);
    until(&f, UI_CHAT_UPLOAD_INDEX_KEY, |u| {
        u["staged_by_conv"][&cid_str]["total"] == 2
    })
    .await;
    call(&f, "chat.close", json!({ "conv": cid })).await;
    f.host.drop_paths(vec![drop_file]);
    until(&f, UI_TOASTS_KEY, |list| {
        list.as_array()
            .is_some_and(|arr| arr.iter().any(|t| t["key"] == "chat.drop.outside_thread"))
    })
    .await;
}
