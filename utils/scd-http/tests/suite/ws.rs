use crate::common;

use futures_util::SinkExt;
use serde_json::json;
use tokio_tungstenite::tungstenite::Message;

use common::{next, send};

#[tokio::test]
async fn subscribe_answers_with_the_snapshot_then_changes_follow() {
    let fixture = common::fixture().await;
    let cookie = fixture.login().await;
    let mut socket = fixture.socket(&cookie).await;
    fixture.counter.set(5);

    send(
        &mut socket,
        json!({ "type": "subscribe", "keys": ["test.counter"] }),
    )
    .await;
    let snapshot = next(&mut socket).await;
    assert_eq!(snapshot["type"], "snapshot");
    assert_eq!(snapshot["keys"], json!(["test.counter"]));
    assert_eq!(snapshot["slices"][0]["key"], "test.counter");
    assert_eq!(snapshot["slices"][0]["value"], 5);

    fixture.counter.set(6);
    let change = next(&mut socket).await;
    assert_eq!(change["type"], "slice");
    assert_eq!(change["key"], "test.counter");
    assert_eq!(change["value"], 6);
    assert!(change["version"].as_u64() > snapshot["slices"][0]["version"].as_u64());
}

#[tokio::test]
async fn only_subscribed_keys_arrive() {
    let fixture = common::fixture().await;
    let cookie = fixture.login().await;
    let mut socket = fixture.socket(&cookie).await;

    send(
        &mut socket,
        json!({ "type": "subscribe", "keys": ["test.ping"] }),
    )
    .await;
    assert_eq!(next(&mut socket).await["type"], "snapshot");

    fixture.counter.set(1);
    fixture.ping.emit(&"hello".to_owned());
    let event = next(&mut socket).await;
    assert_eq!(
        event,
        json!({ "type": "event", "name": "test.ping", "payload": "hello" })
    );

    send(
        &mut socket,
        json!({ "type": "unsubscribe", "keys": ["test.ping"] }),
    )
    .await;
    send(
        &mut socket,
        json!({ "type": "subscribe", "keys": ["test.counter"] }),
    )
    .await;
    let snapshot = next(&mut socket).await;
    assert_eq!(snapshot["slices"][0]["value"], 1);
    fixture.ping.emit(&"lost".to_owned());
    fixture.counter.set(2);
    assert_eq!(next(&mut socket).await["value"], 2);
}

#[tokio::test]
async fn a_slow_client_is_resynced_from_a_snapshot() {
    let fixture = common::fixture().await;
    let cookie = fixture.login().await;
    let mut socket = fixture.socket(&cookie).await;
    send(
        &mut socket,
        json!({ "type": "subscribe", "keys": ["test.counter"] }),
    )
    .await;
    next(&mut socket).await;

    for value in 1..=20_000 {
        fixture.counter.set(value);
    }
    let message = next(&mut socket).await;
    assert_eq!(message["type"], "snapshot");
    assert_eq!(message["slices"][0]["value"], 20_000);
}

#[tokio::test]
async fn a_message_that_is_not_the_protocol_closes_the_socket() {
    let fixture = common::fixture().await;
    let cookie = fixture.login().await;
    let mut socket = fixture.socket(&cookie).await;
    socket.send(Message::text("hello")).await.unwrap();
    let closed = tokio::time::timeout(std::time::Duration::from_secs(5), async {
        use futures_util::StreamExt;
        loop {
            match socket.next().await {
                None | Some(Err(_)) | Some(Ok(Message::Close(_))) => break,
                Some(Ok(_)) => {}
            }
        }
    })
    .await;
    assert!(closed.is_ok());
}
