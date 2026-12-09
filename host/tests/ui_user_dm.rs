mod common;
#[path = "chat_support/mod.rs"]
mod support;

use common::eventually;
use sc_auth::Auth;
use sc_chat::testkit::fixtures::view;
use sc_chat::testkit::{ME, PEER};
use sc_chat_app::{Chat, STATUS_KEY};
use serde_json::json;
use support::{Stack, TOKEN, conv, user as chat_user};

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn other_user_dm_shortcut_starts_direct_chat_conversation() {
    let stack = Stack::start().await;
    let origin = stack.origin.base.clone();
    let pin = stack.origin.pin();
    let fixture = common::start_custom(
        |_| {},
        move |setup| {
            setup.chat.origin = Some(origin);
            setup.chat.pin = Some(pin);
        },
    )
    .await;
    let chat = fixture.host.app().state::<Chat>().clone();
    let dm = conv(9);
    let dm_id = dm.id;
    stack.script(&chat, vec![], vec![chat_user(PEER, "Peer")]);
    stack
        .server
        .json("POST", "/chat/conversations", view(dm_id, 0));
    fixture
        .host
        .app()
        .state::<Auth>()
        .set_session(TOKEN)
        .await
        .unwrap();
    eventually("chat ready", || {
        let store = fixture.host.app().store().clone();
        async move {
            store
                .get(STATUS_KEY)
                .is_some_and(|v| v.value["phase"] == "ready" && v.value["user"] == ME)
        }
    })
    .await;

    let cookie = fixture.login().await;
    let conv_id = fixture
        .rpc(
            &cookie,
            "ui.chat_start_direct",
            json!({ "userId": format!("soundcloud:users:{PEER}") }),
        )
        .await;
    assert_eq!(conv_id, json!(dm_id.to_string()));
}
