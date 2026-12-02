use axum::body::Bytes;
use axum::extract::State;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::response::Response;
use sc_app::Feed;
use sc_rpc::{ClientMsg, ServerMsg};
use tokio::sync::mpsc;

use crate::auth::Session;
use crate::state::Shared;
use crate::streams::{StreamMsg, Streams};

pub async fn upgrade(
    Session(scope): Session,
    State(shared): State<Shared>,
    socket: WebSocketUpgrade,
) -> Response {
    let feed = shared.app.feed(scope);
    let (streams, frames) = Streams::new(shared.app.clone(), scope);
    socket.on_upgrade(|socket| run(socket, feed, streams, frames))
}

async fn run(
    mut socket: WebSocket,
    mut feed: Feed,
    mut streams: Streams,
    mut frames: mpsc::Receiver<Bytes>,
) {
    loop {
        tokio::select! {
            incoming = socket.recv() => match incoming {
                Some(Ok(Message::Text(text))) => {
                    if let Ok(message) = serde_json::from_str::<StreamMsg>(&text) {
                        match message {
                            StreamMsg::Listen { streams: names } => {
                                let answer = streams.listen(names);
                                if socket.send(Message::Text(answer.into())).await.is_err() {
                                    break;
                                }
                            }
                            StreamMsg::Unlisten { streams: names } => streams.unlisten(&names),
                        }
                        continue;
                    }
                    let Ok(message) = serde_json::from_str::<ClientMsg>(&text) else {
                        break;
                    };
                    let answer = match message {
                        ClientMsg::Subscribe { keys } => Some(feed.subscribe(keys)),
                        ClientMsg::Unsubscribe { keys } => {
                            feed.unsubscribe(&keys);
                            None
                        }
                    };
                    if let Some(answer) = answer && send(&mut socket, &answer).await.is_err() {
                        break;
                    }
                }
                Some(Ok(Message::Close(_))) | Some(Err(_)) | None => break,
                Some(Ok(_)) => {}
            },
            Some(frame) = frames.recv() => {
                if socket.send(Message::Binary(frame)).await.is_err() {
                    break;
                }
            },
            outgoing = feed.next() => match outgoing {
                Some(message) => {
                    if send(&mut socket, &message).await.is_err() {
                        break;
                    }
                }
                None => break,
            },
        }
    }
}

async fn send(socket: &mut WebSocket, message: &ServerMsg) -> Result<(), axum::Error> {
    let text = serde_json::to_string(message).expect("push message serializes");
    socket.send(Message::Text(text.into())).await
}
