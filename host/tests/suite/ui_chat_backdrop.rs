use crate::chat_support as support;
use crate::common;

use std::collections::HashMap;
use std::time::Duration;

use image::{ImageBuffer, Rgb};
use sc_app::Change;
use sc_auth::Auth;
use sc_chat::ConvId;
use sc_chat::testkit::fixtures::{answer, view};
use sc_chat::testkit::{ME, PEER};
use sc_chat_app::{Chat, STATUS_KEY};
use scd_host::{
    UI_CHAT_BACKDROP_DIALOG_KEY, UI_CHAT_BACKDROP_FAMILY, UI_CHAT_BACKDROP_STORED_KEY,
    measure_bytes,
};
use serde_json::{Value, json};
use support::feed::entry_of;
use support::media::{photo_post, storage_items_json};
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

fn solid_png(rgb: [u8; 3]) -> Vec<u8> {
    let img = ImageBuffer::from_pixel(16, 16, Rgb(rgb));
    let mut out = Vec::new();
    let mut cur = std::io::Cursor::new(&mut out);
    img.write_to(&mut cur, image::ImageFormat::Png).unwrap();
    out
}

#[test]
fn backdrop_luminance_measures_bright_dark_and_rejects_bad_bytes() {
    let bright = measure_bytes(&solid_png([245, 245, 245])).expect("bright png");
    assert!(bright.mean > 0.85);
    assert!(bright.low > 0.85);
    assert!(bright.high > 0.85);

    let dark = measure_bytes(&solid_png([12, 12, 16])).expect("dark png");
    assert!(dark.mean < 0.05);
    assert!(dark.high < 0.05);

    assert!(measure_bytes(b"not an image").is_none());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn backdrop_picker_set_stored_hide_escape_and_error() {
    let (stack, f, cid) = start_ready().await;
    let layer_key = format!("{UI_CHAT_BACKDROP_FAMILY}{cid}");
    let members_path = format!("/chat/conversations/{cid}/members");
    let messages_path = format!("/chat/conversations/{cid}/messages");
    let backdrop_path = format!("/chat/conversations/{cid}/backdrop");
    let members_json = json!([
        { "user_id": ME, "role": "owner", "state": "active", "accepted": true, "joined_seq": 0, "invited_by": null },
        { "user_id": PEER, "role": "member", "state": "active", "accepted": true, "joined_seq": 0, "invited_by": null }
    ]);
    stack.server.json(
        "GET",
        &messages_path,
        json!({ "messages": [], "more": false }),
    );
    stack
        .server
        .json("GET", &members_path, members_json.clone());
    stack.server.json("GET", &members_path, members_json);
    call(&f, "chat.open", json!({ "conv": cid.to_string() })).await;

    call(
        &f,
        "ui.chat_backdrop_open",
        json!({ "kind": "picker", "scope": cid.to_string() }),
    )
    .await;

    let dlg = until(&f, UI_CHAT_BACKDROP_DIALOG_KEY, |d| {
        d["kind"] == "picker" && d["access"] == "ready"
    })
    .await;
    assert_eq!(dlg["presets_enabled"], true);
    assert_eq!(dlg["current_key"], "none");
    assert_eq!(dlg["presets"].as_array().unwrap().len(), 13);
    assert_eq!(dlg["presets"][0]["tone"], "dark");

    let layer = until(&f, &layer_key, |l| l["held"] == true).await;
    assert_eq!(layer["shown"]["kind"], "none");
    assert_eq!(layer["info_row"]["visible"], true);

    let mut conv_with_bg = view(cid, 2);
    conv_with_bg["backdrop"] = json!({ "kind": "preset", "id": "aurora", "by": ME });
    let conv_path = format!("/chat/conversations/{cid}");
    stack
        .server
        .json("PUT", &backdrop_path, conv_with_bg.clone());
    stack.server.json("GET", &conv_path, conv_with_bg);

    call(&f, "ui.chat_backdrop_set", json!({ "preset": "aurora" })).await;
    let known_media = Uuid::from_u128(0x5201);
    let mut entry = entry_of(cid, 3, vec![photo_post(cid, 3, known_media)]);
    entry["rev"] = json!(2);
    stack.origin.feed.offer(answer(2, INC, vec![entry]));
    f.host.app().state::<Chat>().runtime().kick();
    stack.origin.feed.applied("backdrop sync").await;
    let layer = until(&f, &layer_key, |l| {
        l["shown"]["kind"] == "preset" && l["shown"]["id"] == "aurora"
    })
    .await;
    assert_eq!(layer["shown"]["tone"], "dark");
    assert_eq!(layer["menu"]["can_toggle_hide"], true);

    stack
        .server
        .json("GET", "/chat/media/mine", storage_items_json(cid, 4));
    call(&f, "ui.chat_backdrop_stored_open", Value::Null).await;
    let stored = until(&f, UI_CHAT_BACKDROP_STORED_KEY, |s| {
        s["open"] == true && s["loaded"] == true
    })
    .await;
    assert_eq!(stored["items"].as_array().unwrap().len(), 1);
    assert_eq!(stored["items"][0]["id"], known_media.to_string());

    call(&f, "ui.close_overlay", Value::Null).await;
    until(&f, UI_CHAT_BACKDROP_STORED_KEY, |s| s["open"] == false).await;
    let dlg_still_open = until(&f, UI_CHAT_BACKDROP_DIALOG_KEY, |d| {
        d["kind"] == "picker" && d["stored_open"] == false
    })
    .await;
    assert_eq!(dlg_still_open["current_key"], "aurora");

    call(&f, "ui.close_overlay", Value::Null).await;
    until(&f, UI_CHAT_BACKDROP_DIALOG_KEY, |d| d["kind"].is_null()).await;
    until(&f, &layer_key, |l| l["held"] == false).await;

    call(
        &f,
        "ui.chat_backdrop_hide",
        json!({ "conv": cid.to_string(), "hidden": true }),
    )
    .await;
    let hidden = until(&f, &layer_key, |l| l["menu"]["hidden"] == true).await;
    assert_eq!(hidden["shown"]["kind"], "none");

    call(
        &f,
        "ui.chat_backdrop_hide",
        json!({ "conv": cid.to_string(), "hidden": false }),
    )
    .await;
    until(&f, &layer_key, |l| {
        l["menu"]["hidden"] == false && l["shown"]["id"] == "aurora"
    })
    .await;

    call(
        &f,
        "ui.chat_backdrop_open",
        json!({ "kind": "picker", "scope": cid.to_string() }),
    )
    .await;
    stack.server.on(
        "PUT",
        &backdrop_path,
        sc_chat::testkit::Step::Json(429, json!({ "error": "request_limit" })),
    );
    call(&f, "ui.chat_backdrop_set", json!({ "preset": "dunes" })).await;
    let limited = until(&f, UI_CHAT_BACKDROP_DIALOG_KEY, |d| {
        d["problem"]["code"] == "request_limit"
    })
    .await;
    assert_eq!(limited["presets_enabled"], false);
    assert_eq!(limited["problem"]["fix"], "wait");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn backdrop_hidden_window_publishes_zero_and_rebuilds_once_on_show() {
    let (stack, f, cid) = start_ready().await;
    let layer_key = format!("{UI_CHAT_BACKDROP_FAMILY}{cid}");
    let messages_path = format!("/chat/conversations/{cid}/messages");
    let members_path = format!("/chat/conversations/{cid}/members");
    let backdrop_path = format!("/chat/conversations/{cid}/backdrop");
    let members_json = json!([
        { "user_id": ME, "role": "owner", "state": "active", "accepted": true, "joined_seq": 0, "invited_by": null },
        { "user_id": PEER, "role": "member", "state": "active", "accepted": true, "joined_seq": 0, "invited_by": null }
    ]);
    stack.server.json(
        "GET",
        &messages_path,
        json!({ "messages": [], "more": false }),
    );
    stack
        .server
        .json("GET", &members_path, members_json.clone());
    stack.server.json("GET", &members_path, members_json);
    call(&f, "chat.open", json!({ "conv": cid.to_string() })).await;
    until(&f, &layer_key, |l| l["info_row"]["access"] == "ready").await;

    let mut rx = f.host.app().store().bus().subscribe();
    f.host.set_surface("main", false);
    common::eventually("drawing off", || {
        let app = f.host.app().clone();
        async move { !app.drawing() }
    })
    .await;
    tokio::time::sleep(Duration::from_millis(60)).await;
    while rx.try_recv().is_ok() {}

    let mut conv_with_bg = view(cid, 3);
    conv_with_bg["backdrop"] = json!({ "kind": "preset", "id": "vinyl", "by": ME });
    let conv_path = format!("/chat/conversations/{cid}");
    stack
        .server
        .json("PUT", &backdrop_path, conv_with_bg.clone());
    stack.server.json("GET", &conv_path, conv_with_bg);
    call(
        &f,
        "chat.backdrop_set",
        json!({ "conv": cid.to_string(), "key": "vinyl" }),
    )
    .await;
    let mut entry = entry_of(cid, 3, Vec::new());
    entry["rev"] = json!(3);
    stack.origin.feed.offer(answer(2, INC, vec![entry]));
    f.host.app().state::<Chat>().runtime().kick();
    stack.origin.feed.applied("hidden backdrop sync").await;
    tokio::time::sleep(Duration::from_millis(120)).await;

    let mut hidden_publishes = 0usize;
    while let Ok(change) = rx.try_recv() {
        if let Change::Slice(changed) = change
            && (changed.key.starts_with(UI_CHAT_BACKDROP_FAMILY)
                || changed.key.as_ref() == UI_CHAT_BACKDROP_DIALOG_KEY
                || changed.key.as_ref() == UI_CHAT_BACKDROP_STORED_KEY)
        {
            hidden_publishes += 1;
        }
    }
    assert_eq!(hidden_publishes, 0);

    f.host.set_surface("main", true);
    until(&f, &layer_key, |l| l["shown"]["id"] == "vinyl").await;
    tokio::time::sleep(Duration::from_millis(80)).await;

    let mut by_key: HashMap<String, Vec<Value>> = HashMap::new();
    while let Ok(change) = rx.try_recv() {
        if let Change::Slice(changed) = change
            && (changed.key.starts_with(UI_CHAT_BACKDROP_FAMILY)
                || changed.key.as_ref() == UI_CHAT_BACKDROP_DIALOG_KEY
                || changed.key.as_ref() == UI_CHAT_BACKDROP_STORED_KEY)
        {
            by_key
                .entry(changed.key.to_string())
                .or_default()
                .push((*changed.value).clone());
        }
    }
    assert!(by_key.contains_key(&layer_key));
    for (key, vals) in &by_key {
        assert!(
            vals.windows(2).all(|w| w[0] != w[1]),
            "consecutive equal publishes on {key}"
        );
    }
}
