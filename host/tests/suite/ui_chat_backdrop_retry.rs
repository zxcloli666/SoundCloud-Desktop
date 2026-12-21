use crate::chat_support as support;
use crate::common;

use std::time::Instant;

use sc_auth::Auth;
use sc_chat::ConvId;
use sc_chat::testkit::fixtures::{answer, view};
use sc_chat::testkit::{ME, PEER};
use sc_chat_app::{Chat, STATUS_KEY};
use scd_host::{UI_CHAT_BACKDROP_DIALOG_KEY, UI_CHAT_BACKDROP_FAMILY};
use serde_json::{Value, json};
use support::feed::entry_of;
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
async fn backdrop_photo_waits_then_retries_instead_of_a_broken_image() {
    let (stack, f, cid) = start_ready().await;
    let layer_key = format!("{UI_CHAT_BACKDROP_FAMILY}{cid}");
    let members = json!([
        { "user_id": ME, "role": "owner", "state": "active", "accepted": true, "joined_seq": 0, "invited_by": null },
        { "user_id": PEER, "role": "member", "state": "active", "accepted": true, "joined_seq": 0, "invited_by": null }
    ]);
    let members_path = format!("/chat/conversations/{cid}/members");
    stack.server.json("GET", &members_path, members.clone());
    stack.server.json("GET", &members_path, members);
    stack.server.json(
        "GET",
        &format!("/chat/conversations/{cid}/messages"),
        json!({ "messages": [], "more": false }),
    );
    let media = Uuid::from_u128(0x5301);
    let mut with_photo = view(cid, 2);
    with_photo["backdrop"] = json!({ "kind": "image", "media_id": media, "by": ME });
    stack
        .server
        .json("GET", &format!("/chat/conversations/{cid}"), with_photo);
    call(&f, "chat.open", json!({ "conv": cid.to_string() })).await;
    let mut entry = entry_of(cid, 2, Vec::new());
    entry["rev"] = json!(2);
    stack.origin.feed.offer(answer(2, INC, vec![entry]));
    f.host.app().state::<Chat>().runtime().kick();
    stack.origin.feed.applied("backdrop photo").await;

    call(
        &f,
        "ui.chat_backdrop_open",
        json!({ "kind": "picker", "scope": cid.to_string() }),
    )
    .await;
    let shown = until(&f, UI_CHAT_BACKDROP_DIALOG_KEY, |d| {
        d["photo"]["kind"] == "current"
    })
    .await;
    assert_eq!(shown["current_key"], "photo");
    assert_eq!(shown["photo"]["media_id"], media.to_string());
    let src = shown["photo"]["src"].clone();

    let failed = json!({ "conv": cid.to_string(), "media_id": media.to_string() });
    call(&f, "ui.chat_backdrop_img_failed", failed.clone()).await;
    let waiting = until(&f, UI_CHAT_BACKDROP_DIALOG_KEY, |d| {
        d["photo"]["kind"] == "waiting"
    })
    .await;
    assert_eq!(waiting["image_src"], Value::Null);
    assert_eq!(waiting["current_key"], "photo");
    let layer = until(&f, &layer_key, |l| l["shown"]["face"] == "waiting").await;
    assert_eq!(layer["shown"]["media_id"], media.to_string());

    let first = Instant::now();
    let back = until(&f, UI_CHAT_BACKDROP_DIALOG_KEY, |d| {
        d["photo"]["kind"] == "current"
    })
    .await;
    let first_wait = first.elapsed().as_millis();
    assert_eq!(back["photo"]["src"], src);
    until(&f, &layer_key, |l| l["shown"]["face"] == "image").await;
    assert!(first_wait < 5_000, "first retry took {first_wait} ms");

    call(&f, "ui.chat_backdrop_img_failed", failed).await;
    until(&f, UI_CHAT_BACKDROP_DIALOG_KEY, |d| {
        d["photo"]["kind"] == "waiting"
    })
    .await;
    let second = Instant::now();
    until(&f, UI_CHAT_BACKDROP_DIALOG_KEY, |d| {
        d["photo"]["kind"] == "current"
    })
    .await;
    let second_wait = second.elapsed().as_millis();
    assert!(
        second_wait > first_wait + 1_000,
        "backoff grows: {first_wait} ms then {second_wait} ms"
    );
}
