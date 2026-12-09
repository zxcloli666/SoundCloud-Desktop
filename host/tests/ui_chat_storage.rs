mod common;
#[path = "chat_support/mod.rs"]
mod support;

use sc_auth::Auth;
use sc_chat::testkit::PEER;
use sc_chat::{ConvId, ConversationKind};
use sc_chat_app::{Chat, STATUS_KEY};
use scd_host::UI_CHAT_STORAGE_SUMMARY_KEY;
use serde_json::{Value, json};
use support::media::{QUOTA, storage_items_json};
use support::{Stack, TOKEN, conv, user};

async fn until(f: &common::Fixture, key: &str, done: impl Fn(&Value) -> bool) -> Value {
    support::until_slice(f.host.app().store(), key, done).await
}

fn usage_row(id: ConvId, bytes: u64) -> Value {
    json!({ "conversation_id": id, "bytes": bytes, "files": 1, "gone": false })
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ui_chat_storage_rows_name_rooms_kept_out_of_the_chat_list() {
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
    let direct = conv(1);
    let mut room = conv(0x6000);
    room.kind = ConversationKind::Room;
    room.title = Some("Late Night Room".to_owned());
    room.room_code = Some("N7K4MX".to_owned());
    let (direct_id, room_id) = (direct.id, room.id);
    let chat = app.state::<Chat>().clone();
    stack.script(&chat, vec![direct, room], vec![user(PEER, "Peer")]);
    f.host.set_surface("main", true);
    app.state::<Auth>().set_session(TOKEN).await.unwrap();
    until(&f, STATUS_KEY, |s| s["phase"] == "ready").await;

    let usage = json!({
        "bytes": 134_144u64,
        "reserved": 0,
        "quota": QUOTA,
        "files": 2,
        "conversations": [usage_row(direct_id, 69_632), usage_row(room_id, 65_536)],
    });
    stack.server.json("GET", "/chat/media/usage", usage.clone());
    stack.server.json("GET", "/chat/media/usage", usage);
    stack
        .server
        .json("GET", "/chat/media/mine", storage_items_json(direct_id, 2));
    app.dispatch("ui.chat_storage_mount", Value::Null)
        .await
        .unwrap();

    let room_key = room_id.to_string();
    let summary = until(&f, UI_CHAT_STORAGE_SUMMARY_KEY, |s| {
        s["conversations"].as_array().is_some_and(|rows| {
            rows.iter()
                .any(|r| r["id"] == room_key && r["kind"] == "room")
        })
    })
    .await;
    let rows = summary["conversations"].as_array().unwrap();
    let room_row = rows.iter().find(|r| r["id"] == room_key).unwrap();
    assert_eq!(room_row["title"], "Late Night Room");
    assert_eq!(room_row["bytes"], 65_536);
    let direct_row = rows.iter().find(|r| r["id"] == direct_id.to_string());
    assert_eq!(direct_row.unwrap()["kind"], "direct");
}
