use crate::common;

use std::time::Duration;

use futures_util::StreamExt;
use serde_json::json;
use tokio::time::timeout;
use tokio_tungstenite::tungstenite::Message;

use common::{Socket, next, send};

async fn assert_silent(socket: &mut Socket, ms: u64) {
    let res = timeout(Duration::from_millis(ms), socket.next()).await;
    assert!(
        res.is_err(),
        "expected no ws frame while hidden, got {res:?}"
    );
}

async fn wait_until(what: &str, mut pred: impl FnMut() -> bool) {
    for _ in 0..100 {
        if pred() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("timed out waiting for {what}");
}

#[tokio::test]
async fn hidden_page_gets_zero_text_and_binary_frames_and_resyncs_once() {
    let fixture = common::fixture().await;
    let cookie = fixture.login().await;
    let mut socket = fixture.socket(&cookie).await;

    send(
        &mut socket,
        json!({ "type": "visibility", "surface": "main", "visible": true }),
    )
    .await;
    send(
        &mut socket,
        json!({ "type": "subscribe", "keys": ["test.counter", "test.ping"] }),
    )
    .await;
    let snap = next(&mut socket).await;
    assert_eq!(snap["type"], "snapshot");

    send(
        &mut socket,
        json!({ "type": "listen", "streams": ["test.hot"] }),
    )
    .await;
    let opened = next(&mut socket).await;
    assert_eq!(opened["type"], "streams");
    let stream_id = opened["ids"]["test.hot"].as_u64().unwrap() as u8;

    let mut listeners = fixture.hot.listeners();
    wait_until("hot stream listener", || {
        *listeners.borrow_and_update() == 1
    })
    .await;

    send(
        &mut socket,
        json!({ "type": "visibility", "surface": "main", "visible": false }),
    )
    .await;
    wait_until("drawing false", || !fixture.app.drawing()).await;
    wait_until("stream listener dropped", || {
        *listeners.borrow_and_update() == 0
    })
    .await;

    fixture.counter.set(10);
    fixture.counter.set(20);
    fixture.counter.set(30);
    fixture
        .hot
        .publish(b"ignored-while-hidden".as_slice().into());
    fixture.ping.emit(&"queued".to_owned());
    assert_silent(&mut socket, 150).await;

    send(
        &mut socket,
        json!({ "type": "visibility", "surface": "main", "visible": true }),
    )
    .await;
    wait_until("drawing true", || fixture.app.drawing()).await;
    wait_until("stream listener restored", || {
        *listeners.borrow_and_update() == 1
    })
    .await;

    let resync = next(&mut socket).await;
    assert_eq!(resync["type"], "snapshot");
    assert_eq!(resync["slices"][0]["key"], "test.counter");
    assert_eq!(resync["slices"][0]["value"], 30);

    let event = next(&mut socket).await;
    assert_eq!(event["type"], "event");
    assert_eq!(event["name"], "test.ping");
    assert_eq!(event["payload"], "queued");

    fixture.hot.publish(b"after-show".as_slice().into());
    let frame = timeout(Duration::from_secs(2), socket.next())
        .await
        .expect("binary frame after show")
        .unwrap()
        .unwrap();
    let Message::Binary(bytes) = frame else {
        panic!("expected binary frame, got {frame:?}");
    };
    assert_eq!(bytes[0], stream_id);
    assert_eq!(&bytes[1..], b"after-show");
}

#[tokio::test]
async fn native_hidden_pauses_delivery_even_when_page_reports_visible() {
    let fixture = common::fixture().await;
    let cookie = fixture.login().await;
    let mut main = fixture.socket(&cookie).await;

    send(
        &mut main,
        json!({ "type": "visibility", "surface": "main", "visible": true }),
    )
    .await;
    send(
        &mut main,
        json!({ "type": "subscribe", "keys": ["test.counter"] }),
    )
    .await;
    assert_eq!(next(&mut main).await["type"], "snapshot");

    fixture.app.set_surface("main", false);
    wait_until("drawing false from native hide", || !fixture.app.drawing()).await;

    fixture.counter.set(77);
    assert_silent(&mut main, 150).await;

    let mut overlay = fixture.socket(&cookie).await;
    send(
        &mut overlay,
        json!({ "type": "visibility", "visible": true }),
    )
    .await;
    send(
        &mut overlay,
        json!({ "type": "subscribe", "keys": ["test.counter"] }),
    )
    .await;
    let overlay_snap = next(&mut overlay).await;
    assert_eq!(overlay_snap["slices"][0]["value"], 77);
    assert!(fixture.app.drawing());

    fixture.counter.set(88);
    let overlay_msg = next(&mut overlay).await;
    assert_eq!(overlay_msg["value"], 88);
    assert_silent(&mut main, 150).await;

    drop(overlay);
    wait_until("drawing false after overlay drop", || {
        !fixture.app.drawing()
    })
    .await;

    fixture.app.set_surface("main", true);
    wait_until("drawing true from native show", || fixture.app.drawing()).await;
    let resync = next(&mut main).await;
    assert_eq!(resync["type"], "snapshot");
    assert_eq!(resync["slices"][0]["value"], 88);
}
