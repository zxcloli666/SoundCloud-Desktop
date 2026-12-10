use crate::common;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use common::port::{NoLists, fake};
use common::rig::{FakeAuth, HOTKEY, Plan, eventually, rig};
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::Notify;

const SSE_HEAD: &str =
    "HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\nconnection: close\r\n\r\n";

struct DualServer {
    base: String,
    chat_hits: Arc<AtomicUsize>,
    chat_notified: Arc<Notify>,
    resolve_hits: Arc<AtomicUsize>,
    resolve_notified: Arc<Notify>,
}

enum ChatMode {
    Say(String),
    Hold { first: String, closed: Arc<Notify> },
}

async fn start_dual_server(resolve_gate: Arc<Notify>, chat: ChatMode) -> DualServer {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let chat_hits = Arc::new(AtomicUsize::new(0));
    let chat_notified = Arc::new(Notify::new());
    let resolve_hits = Arc::new(AtomicUsize::new(0));
    let resolve_notified = Arc::new(Notify::new());
    let chat_mode = Arc::new(chat);
    let (ch, cn, rh, rn) = (
        chat_hits.clone(),
        chat_notified.clone(),
        resolve_hits.clone(),
        resolve_notified.clone(),
    );
    tokio::spawn(async move {
        while let Ok((socket, _)) = listener.accept().await {
            tokio::spawn(handle_dual(
                socket,
                resolve_gate.clone(),
                chat_mode.clone(),
                ch.clone(),
                cn.clone(),
                rh.clone(),
                rn.clone(),
            ));
        }
    });
    DualServer {
        base,
        chat_hits,
        chat_notified,
        resolve_hits,
        resolve_notified,
    }
}

async fn read_route(socket: &mut TcpStream) -> Option<String> {
    let mut raw = Vec::new();
    let mut buf = [0u8; 4096];
    let end = loop {
        if let Some(at) = raw.windows(4).position(|w| w == b"\r\n\r\n") {
            break at;
        }
        let read = socket.read(&mut buf).await.ok()?;
        if read == 0 {
            return None;
        }
        raw.extend_from_slice(&buf[..read]);
    };
    let head = String::from_utf8_lossy(&raw[..end]);
    let mut lines = head.split("\r\n");
    let path = lines.next()?.split(' ').nth(1)?.to_owned();
    let length = lines
        .filter_map(|line| line.split_once(':'))
        .find(|(k, _)| k.trim().eq_ignore_ascii_case("content-length"))
        .and_then(|(_, v)| v.trim().parse::<usize>().ok())
        .unwrap_or(0);
    let mut body_len = raw.len().saturating_sub(end + 4);
    while body_len < length {
        let read = socket.read(&mut buf).await.ok()?;
        if read == 0 {
            break;
        }
        body_len += read;
    }
    Some(path.split('?').next().unwrap_or_default().to_owned())
}

async fn handle_dual(
    mut socket: TcpStream,
    resolve_gate: Arc<Notify>,
    chat: Arc<ChatMode>,
    chat_hits: Arc<AtomicUsize>,
    chat_notified: Arc<Notify>,
    resolve_hits: Arc<AtomicUsize>,
    resolve_notified: Arc<Notify>,
) {
    let Some(route) = read_route(&mut socket).await else {
        return;
    };
    if route == "/search/resolve" {
        resolve_hits.fetch_add(1, Ordering::SeqCst);
        resolve_notified.notify_waiters();
        resolve_gate.notified().await;
        let body = r#"{"results":{}}"#;
        let reply = format!(
            "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
            body.len()
        );
        let _ = socket.write_all(reply.as_bytes()).await;
        let _ = socket.shutdown().await;
        return;
    }
    if route == "/voice/chat" {
        chat_hits.fetch_add(1, Ordering::SeqCst);
        chat_notified.notify_waiters();
        let _ = socket.write_all(SSE_HEAD.as_bytes()).await;
        match &*chat {
            ChatMode::Say(text) => {
                let say = format!("event: say\ndata: {}\n\n", json!({ "text": text }));
                let _ = socket.write_all(say.as_bytes()).await;
                let _ = socket.write_all(b"event: done\ndata: {}\n\n").await;
                let _ = socket.flush().await;
            }
            ChatMode::Hold { first, closed } => {
                let say = format!("event: say\ndata: {}\n\n", json!({ "text": first }));
                let _ = socket.write_all(say.as_bytes()).await;
                let _ = socket.flush().await;
                let mut drain = [0u8; 64];
                while socket.read(&mut drain).await.is_ok_and(|n| n > 0) {}
                closed.notify_one();
            }
        }
        let _ = socket.shutdown().await;
        return;
    }
    let body = "{}";
    let reply = format!(
        "HTTP/1.1 404 Not Found\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
        body.len()
    );
    let _ = socket.write_all(reply.as_bytes()).await;
    let _ = socket.shutdown().await;
}

async fn enable(rig: &common::rig::Rig) {
    rig.call(
        "voice.patch",
        json!({
            "enabled": true,
            "llm": true,
            "speak": { "replies": false },
            "activation": { "hotkey": HOTKEY }
        }),
    )
    .await
    .unwrap();
    eventually("voice ready", || {
        rig.slice("voice.activation")["hotkey"] != Value::Null
    })
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn voice_heard_updates_slice_and_adopts_lookahead_chat_through_pump() {
    let resolve_gate = Arc::new(Notify::new());
    let server =
        start_dual_server(resolve_gate.clone(), ChatMode::Say("Всё отлично!".into())).await;
    let rig = rig(Plan {
        api: server.base.clone(),
        bind: Some((fake(), Arc::new(NoLists))),
        ..Plan::default()
    });
    enable(&rig).await;

    let wait_resolve = server.resolve_notified.notified();
    tokio::pin!(wait_resolve);
    wait_resolve.as_mut().enable();
    let wait_chat = server.chat_notified.notified();
    tokio::pin!(wait_chat);
    wait_chat.as_mut().enable();

    rig.call("voice.text", json!({ "text": "как дела" }))
        .await
        .unwrap();

    if server.resolve_hits.load(Ordering::SeqCst) == 0 {
        tokio::time::timeout(Duration::from_secs(10), wait_resolve)
            .await
            .expect("catalog resolve never arrived");
    }
    if server.chat_hits.load(Ordering::SeqCst) == 0 {
        tokio::time::timeout(Duration::from_secs(10), wait_chat)
            .await
            .expect("lookahead chat never started before resolve");
    }
    eventually("voice.heard populated by Event::Heard", || {
        let heard = rig.slice("voice.heard");
        heard["final"] == "как дела" && heard["partial"] == ""
    })
    .await;
    assert_eq!(server.chat_hits.load(Ordering::SeqCst), 1);

    resolve_gate.notify_waiters();
    eventually("adopted lookahead chat completed", || {
        let reply = rig.slice("voice.reply");
        reply["done"] == true && reply["text"] == "Всё отлично!"
    })
    .await;
    assert_eq!(server.chat_hits.load(Ordering::SeqCst), 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn engine_cancelled_event_cancels_active_chat_round_through_pump() {
    let resolve_gate = Arc::new(Notify::new());
    let closed = Arc::new(Notify::new());
    let server = start_dual_server(
        resolve_gate.clone(),
        ChatMode::Hold {
            first: "Думаю...".into(),
            closed: closed.clone(),
        },
    )
    .await;
    let rig = rig(Plan {
        api: server.base.clone(),
        bind: Some((fake(), Arc::new(NoLists))),
        ..Plan::default()
    });
    enable(&rig).await;

    rig.call("voice.text", json!({ "text": "расскажи мне историю" }))
        .await
        .unwrap();
    resolve_gate.notify_waiters();
    eventually("chat round streaming", || {
        rig.slice("voice.reply")["text"] == "Думаю..." && rig.slice("voice.chat")["busy"] == true
    })
    .await;

    let wait_closed = closed.notified();
    tokio::pin!(wait_closed);
    wait_closed.as_mut().enable();
    rig.auth.set(FakeAuth {
        premium: false,
        logged_in: true,
    });
    tokio::time::timeout(Duration::from_secs(10), wait_closed)
        .await
        .expect("engine cancellation did not abort the active LLM round");
    eventually("chat no longer busy", || {
        rig.slice("voice.chat")["busy"] == false
    })
    .await;
}
