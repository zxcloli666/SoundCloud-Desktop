use std::sync::atomic::Ordering;

use axum::body::Bytes;
use axum::extract::State;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::response::Response;
use sc_app::{App, Feed};
use sc_rpc::{ClientMsg, ServerMsg};
use serde::Serialize;
use tokio::sync::mpsc;

use crate::auth::Session;
use crate::state::Shared;
use crate::streams::{Streams, WsControl};

struct SurfaceGuard {
    app: App,
    conn_id: u64,
    surface: Option<String>,
}

impl SurfaceGuard {
    fn set(&mut self, surface: String, visible: bool) {
        if self.surface.as_deref() != Some(surface.as_str())
            && let Some(prev) = self.surface.take()
        {
            self.app.drop_page_surface(&prev, self.conn_id);
        }
        self.app.set_page_surface(&surface, self.conn_id, visible);
        self.surface = Some(surface);
    }
}

impl Drop for SurfaceGuard {
    fn drop(&mut self) {
        if let Some(surface) = self.surface.take() {
            self.app.drop_page_surface(&surface, self.conn_id);
        }
    }
}

pub async fn upgrade(
    Session(scope): Session,
    State(shared): State<Shared>,
    socket: WebSocketUpgrade,
) -> Response {
    let app = shared.app.clone();
    let conn_id = shared.next_conn.fetch_add(1, Ordering::Relaxed);
    let feed = app.feed(scope);
    let (streams, frames) = Streams::new(app.clone(), scope);
    socket.on_upgrade(move |socket| run(socket, app, conn_id, feed, streams, frames))
}

async fn run(
    mut socket: WebSocket,
    app: App,
    conn_id: u64,
    mut feed: Feed,
    mut streams: Streams,
    mut frames: mpsc::Receiver<Bytes>,
) {
    let default_surface = format!("ws:{conn_id}");
    let mut guard = SurfaceGuard {
        app: app.clone(),
        conn_id,
        surface: None,
    };
    let mut page_visible = true;
    let mut surfaces_rx = app.watch_surfaces();
    loop {
        let watch_surfaces = async {
            if guard.surface.is_some() {
                surfaces_rx.changed().await
            } else {
                std::future::pending().await
            }
        };
        tokio::select! {
            biased;
            incoming = socket.recv() => match incoming {
                Some(Ok(Message::Text(text))) => {
                    if let Ok(control) = serde_json::from_str::<WsControl>(&text) {
                        match control {
                            WsControl::Visibility { visible, surface } => {
                                let id = surface
                                    .as_deref()
                                    .map(str::trim)
                                    .filter(|s| !s.is_empty())
                                    .map(str::to_owned)
                                    .unwrap_or_else(|| default_surface.clone());
                                page_visible = visible;
                                guard.set(id, visible);
                                let _ = surfaces_rx.borrow_and_update();
                                if sync_pause(
                                    &mut socket,
                                    &app,
                                    guard.surface.as_deref(),
                                    page_visible,
                                    &mut feed,
                                    &mut streams,
                                    &mut frames,
                                )
                                .await
                                .is_err()
                                {
                                    break;
                                }
                            }
                            WsControl::Listen { streams: names } => {
                                let answer = streams.listen(names);
                                if !feed.is_paused() && send(&mut socket, &answer).await.is_err() {
                                    break;
                                }
                            }
                            WsControl::Unlisten { streams: names } => streams.unlisten(&names),
                        }
                        continue;
                    }
                    let Ok(message) = serde_json::from_str::<ClientMsg>(&text) else {
                        break;
                    };
                    let answer = match message {
                        ClientMsg::Subscribe { keys } => {
                            if feed.is_paused() {
                                feed.track(keys);
                                None
                            } else {
                                Some(feed.subscribe(keys))
                            }
                        }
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
            changed = watch_surfaces => {
                if changed.is_err() {
                    break;
                }
                let _ = surfaces_rx.borrow_and_update();
                if sync_pause(
                    &mut socket,
                    &app,
                    guard.surface.as_deref(),
                    page_visible,
                    &mut feed,
                    &mut streams,
                    &mut frames,
                )
                .await
                .is_err()
                {
                    break;
                }
            }
            Some(frame) = frames.recv() => {
                if !feed.is_paused() && socket.send(Message::Binary(frame)).await.is_err() {
                    break;
                }
            },
            outgoing = feed.next() => match outgoing {
                Some(message) => {
                    if !effective_visible(&app, guard.surface.as_deref(), page_visible) {
                        let _ = surfaces_rx.borrow_and_update();
                        if sync_pause(
                            &mut socket,
                            &app,
                            guard.surface.as_deref(),
                            page_visible,
                            &mut feed,
                            &mut streams,
                            &mut frames,
                        )
                        .await
                        .is_err()
                        {
                            break;
                        }
                        if matches!(message, ServerMsg::Slice { .. }) {
                            continue;
                        }
                    }
                    if send(&mut socket, &message).await.is_err() {
                        break;
                    }
                }
                None => break,
            },
        }
    }
}

fn effective_visible(app: &App, surface: Option<&str>, page_visible: bool) -> bool {
    page_visible
        && surface
            .and_then(|id| app.native_surface(id))
            .unwrap_or(true)
}

async fn sync_pause(
    socket: &mut WebSocket,
    app: &App,
    surface: Option<&str>,
    page_visible: bool,
    feed: &mut Feed,
    streams: &mut Streams,
    frames: &mut mpsc::Receiver<Bytes>,
) -> Result<(), axum::Error> {
    let visible = effective_visible(app, surface, page_visible);
    let paused = !visible;
    streams.set_paused(paused);
    if paused {
        while frames.try_recv().is_ok() {}
        let _ = feed.set_paused(true);
        return Ok(());
    }
    if feed.is_paused() {
        tokio::task::yield_now().await;
    }
    if let Some(resync) = feed.set_paused(false) {
        send(socket, &resync).await?;
    }
    Ok(())
}

async fn send<T: Serialize>(socket: &mut WebSocket, message: &T) -> Result<(), axum::Error> {
    let text = serde_json::to_string(message).expect("push message serializes");
    socket.send(Message::Text(text.into())).await
}
