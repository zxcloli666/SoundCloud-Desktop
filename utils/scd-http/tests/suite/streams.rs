use crate::common;

use std::time::Duration;

use futures_util::StreamExt;
use sc_app::Stream;
use serde_json::{Value, json};
use tokio_tungstenite::tungstenite::Message;

use common::{Socket, next, send};

async fn listen(socket: &mut Socket, names: &[&str]) -> Value {
    send(socket, json!({ "type": "listen", "streams": names })).await;
    let answer = next(socket).await;
    assert_eq!(answer["type"], "streams");
    answer["ids"].clone()
}

async fn frame(socket: &mut Socket) -> Vec<u8> {
    loop {
        let message = tokio::time::timeout(Duration::from_secs(5), socket.next())
            .await
            .expect("no frame in time")
            .unwrap()
            .unwrap();
        if let Message::Binary(bytes) = message {
            return bytes.to_vec();
        }
    }
}

async fn until_listeners(stream: &Stream, count: usize) {
    let mut listeners = stream.listeners();
    tokio::time::timeout(
        Duration::from_secs(5),
        listeners.wait_for(|now| *now == count),
    )
    .await
    .expect("listener count never settled")
    .unwrap();
}

#[tokio::test]
async fn a_listened_stream_sends_the_id_byte_then_the_frame() {
    let fixture = common::fixture().await;
    let cookie = fixture.login().await;
    let mut socket = fixture.socket(&cookie).await;
    let ids = listen(&mut socket, &["test.hot", "test.warm"]).await;
    assert_eq!(ids.as_object().unwrap().len(), 2);
    let hot = ids["test.hot"].as_u64().unwrap() as u8;
    let warm = ids["test.warm"].as_u64().unwrap() as u8;
    assert_ne!(hot, warm);
    assert!((1..=255).contains(&hot) && (1..=255).contains(&warm));
    fixture.hot.publish(vec![7, 8, 9].into());
    assert_eq!(frame(&mut socket).await, [hot, 7, 8, 9]);
    fixture.warm.publish(vec![1].into());
    assert_eq!(frame(&mut socket).await, [warm, 1]);
}

#[tokio::test]
async fn unlisten_and_close_drop_the_listeners() {
    let fixture = common::fixture().await;
    let cookie = fixture.login().await;
    let mut socket = fixture.socket(&cookie).await;
    listen(&mut socket, &["test.hot", "test.warm"]).await;
    until_listeners(&fixture.hot, 1).await;
    send(
        &mut socket,
        json!({ "type": "unlisten", "streams": ["test.hot"] }),
    )
    .await;
    until_listeners(&fixture.hot, 0).await;
    assert!(fixture.warm.listening());
    socket.close(None).await.unwrap();
    until_listeners(&fixture.warm, 0).await;
}

#[tokio::test]
async fn unknown_and_foreign_names_are_refused() {
    let fixture = common::fixture().await;
    let cookie = fixture.login_scoped().await;
    let mut socket = fixture.socket(&cookie).await;
    let ids = listen(&mut socket, &["nope", "test.private", "test.hot"]).await;
    assert_eq!(ids.as_object().unwrap().len(), 1);
    assert!(ids["test.hot"].is_u64());
    assert!(!fixture.private.listening());

    let cookie = fixture.login().await;
    let mut socket = fixture.socket(&cookie).await;
    let ids = listen(&mut socket, &["test.private"]).await;
    assert!(ids["test.private"].is_u64());
}

#[tokio::test]
async fn ids_are_not_reused_while_live_and_not_shared_between_sockets() {
    let fixture = common::fixture().await;
    let cookie = fixture.login().await;
    let mut socket = fixture.socket(&cookie).await;
    let first = listen(&mut socket, &["test.hot"]).await["test.hot"].clone();
    let second = listen(&mut socket, &["test.warm"]).await["test.warm"].clone();
    assert_ne!(first, second);
    let again = listen(&mut socket, &["test.hot"]).await["test.hot"].clone();
    assert_eq!(again, first);
    until_listeners(&fixture.hot, 1).await;

    send(
        &mut socket,
        json!({ "type": "unlisten", "streams": ["test.hot"] }),
    )
    .await;
    until_listeners(&fixture.hot, 0).await;
    let third = listen(&mut socket, &["test.private"]).await["test.private"].clone();
    assert_ne!(third, second);

    let mut other = fixture.socket(&cookie).await;
    let ids = listen(&mut other, &["test.warm"]).await;
    assert!(ids["test.warm"].is_u64());
    fixture.warm.publish(vec![5].into());
    let id = ids["test.warm"].as_u64().unwrap() as u8;
    assert_eq!(frame(&mut other).await, [id, 5]);
}

#[test]
fn stream_wire_types_match_json_shape() {
    use scd_http::{StreamsMsg, WsControl};
    use std::collections::BTreeMap;

    let listen = WsControl::Listen {
        streams: vec!["player.spectrum".to_owned()],
    };
    assert_eq!(
        serde_json::to_value(&listen).unwrap(),
        json!({ "type": "listen", "streams": ["player.spectrum"] })
    );
    assert_eq!(
        serde_json::from_value::<WsControl>(json!({
            "type": "unlisten",
            "streams": ["player.spectrum"]
        }))
        .unwrap(),
        WsControl::Unlisten {
            streams: vec!["player.spectrum".to_owned()],
        }
    );
    let vis = WsControl::Visibility {
        visible: false,
        surface: Some("main".to_owned()),
    };
    assert_eq!(
        serde_json::to_value(&vis).unwrap(),
        json!({ "type": "visibility", "visible": false, "surface": "main" })
    );
    assert_eq!(
        serde_json::from_value::<WsControl>(json!({ "type": "visibility", "visible": true }))
            .unwrap(),
        WsControl::Visibility {
            visible: true,
            surface: None,
        }
    );
    let mut ids = BTreeMap::new();
    ids.insert("player.spectrum".to_owned(), 1);
    let answer = StreamsMsg::Streams { ids };
    let wire = serde_json::to_value(&answer).unwrap();
    assert_eq!(
        wire,
        json!({ "type": "streams", "ids": { "player.spectrum": 1 } })
    );
    assert_eq!(serde_json::from_value::<StreamsMsg>(wire).unwrap(), answer);
}
