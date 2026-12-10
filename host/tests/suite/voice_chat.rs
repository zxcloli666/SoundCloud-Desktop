use crate::common;

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use common::{answer, bases, legacy_files, start_custom};
use sc_api::testing::{Hit, Server, endpoints};
use scd_voice_agent::{VoiceSetup, all_tool_targets};
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::Notify;

const SSE_HEAD: &str =
    "HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\nconnection: close\r\n\r\n";

enum ChatScript {
    Sse(Vec<String>),
    Hold { first: String, closed: Arc<Notify> },
}

fn track(n: u32, title: &str) -> Value {
    json!({
        "id": n,
        "urn": format!("soundcloud:tracks:{n}"),
        "title": title,
        "duration": 200_000,
        "user": { "id": 7, "urn": "soundcloud:users:7", "username": "fixture" },
    })
}

async fn start_api(scripts: Vec<ChatScript>) -> (String, Arc<Mutex<Vec<Value>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let queue = Arc::new(Mutex::new(VecDeque::from(scripts)));
    let bodies = Arc::new(Mutex::new(Vec::new()));
    let recorded = bodies.clone();
    tokio::spawn(async move {
        while let Ok((socket, _)) = listener.accept().await {
            let queue = queue.clone();
            let recorded = recorded.clone();
            tokio::spawn(handle_conn(socket, queue, recorded));
        }
    });
    (base, bodies)
}

async fn handle_conn(
    mut socket: TcpStream,
    queue: Arc<Mutex<VecDeque<ChatScript>>>,
    bodies: Arc<Mutex<Vec<Value>>>,
) {
    let mut raw = Vec::new();
    let mut buf = [0u8; 4096];
    let end = loop {
        if let Some(at) = raw.windows(4).position(|w| w == b"\r\n\r\n") {
            break at;
        }
        let read = socket.read(&mut buf).await.unwrap_or(0);
        if read == 0 {
            return;
        }
        raw.extend_from_slice(&buf[..read]);
    };
    let head = String::from_utf8_lossy(&raw[..end]).into_owned();
    let mut lines = head.split("\r\n");
    let first_line = lines.next().unwrap_or_default();
    let mut parts = first_line.split(' ');
    let method = parts.next().unwrap_or_default().to_owned();
    let path = parts.next().unwrap_or_default().to_owned();
    let headers: Vec<(String, String)> = lines
        .filter_map(|line| line.split_once(':'))
        .map(|(k, v)| (k.trim().to_lowercase(), v.trim().to_owned()))
        .collect();
    let length = headers
        .iter()
        .find(|(k, _)| k == "content-length")
        .and_then(|(_, v)| v.parse::<usize>().ok())
        .unwrap_or(0);
    let mut body = raw[end + 4..].to_vec();
    while body.len() < length {
        let read = socket.read(&mut buf).await.unwrap_or(0);
        if read == 0 {
            break;
        }
        body.extend_from_slice(&buf[..read]);
    }

    let route = path.split('?').next().unwrap_or_default();
    if route == "/voice/chat" {
        if let Ok(parsed) = serde_json::from_slice::<Value>(&body) {
            bodies.lock().unwrap().push(parsed);
        }
        let script = queue
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or_else(|| ChatScript::Sse(vec!["event: done\ndata: {}\n\n".into()]));
        let _ = socket.write_all(SSE_HEAD.as_bytes()).await;
        match script {
            ChatScript::Sse(chunks) => {
                for chunk in chunks {
                    let _ = socket.write_all(chunk.as_bytes()).await;
                    let _ = socket.flush().await;
                }
            }
            ChatScript::Hold { first, closed } => {
                let _ = socket.write_all(first.as_bytes()).await;
                let _ = socket.flush().await;
                let mut drain = [0u8; 64];
                while socket.read(&mut drain).await.is_ok_and(|n| n > 0) {}
                closed.notify_one();
            }
        }
        let _ = socket.shutdown().await;
        return;
    }

    let (status, reply_body) = if route == "/me/subscription" {
        (200u16, r#"{"premium":true}"#.to_owned())
    } else {
        let hit = Hit {
            method,
            path,
            headers,
            body: String::from_utf8_lossy(&body).into_owned(),
        };
        let rep = answer(&hit);
        (rep.status, rep.body)
    };
    let resp = format!(
        "HTTP/1.1 {status} OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{reply_body}",
        reply_body.len()
    );
    let _ = socket.write_all(resp.as_bytes()).await;
    let _ = socket.shutdown().await;
}

async fn until(what: &str, mut check: impl AsyncFnMut() -> bool) {
    let deadline = std::time::Instant::now() + Duration::from_secs(60);
    while !check().await {
        assert!(
            std::time::Instant::now() < deadline,
            "never happened: {what}"
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

fn reader(fixture: &common::Fixture) -> impl Fn(&str) -> Value {
    let app = fixture.host.app().clone();
    move |key: &str| {
        let slice = app.snapshot(&[key.to_owned()]);
        (*slice.slices[0].value).clone()
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn voice_text_drives_chat_turn_with_tool_calls_and_changes_the_real_player() {
    let closed = Arc::new(Notify::new());
    let (base, bodies) = start_api(vec![
        ChatScript::Sse(vec![
            "event: action\ndata: {\"name\":\"volume\",\"args\":{\"mode\":\"set\",\"value\":30}}\n\n".into(),
            "event: action\ndata: {\"name\":\"pause\",\"args\":{}}\n\n".into(),
            "event: say\ndata: {\"text\":\"Сделала потише и поставила на паузу.\"}\n\n".into(),
            "event: done\ndata: {}\n\n".into(),
        ]),
        ChatScript::Hold {
            first: "event: say\ndata: {\"text\":\"Думаю...\"}\n\n".into(),
            closed: closed.clone(),
        },
    ])
    .await;
    let status = Server::closed().await;
    let fixture = start_custom(legacy_files, |setup| {
        setup.api = endpoints(&base, &base, &status);
        setup.bases = bases(&base);
        setup.voice = VoiceSetup::system();
    })
    .await;
    let cookie = fixture.login().await;
    fixture
        .rpc(
            &cookie,
            "voice.patch",
            json!({"enabled": true, "llm": true, "speak": {"replies": false}}),
        )
        .await;
    let app = fixture.host.app();
    for method in all_tool_targets() {
        assert!(app.has_method(method), "{method} is missing");
    }

    let queue = json!([track(1, "Один"), track(2, "Два")]);
    fixture
        .rpc(
            &cookie,
            "player.play",
            json!({"track": track(1, "Один"), "queue": queue}),
        )
        .await;
    fixture
        .rpc(&cookie, "player.set_volume", json!({"volume": 50}))
        .await;
    let read = reader(&fixture);
    until("playing at 50", async || {
        read("player.now")["playing"] == true && read("player.now")["volume"] == 50
    })
    .await;
    until("star ready", async || read("voice.access")["star"] == true).await;

    fixture
        .rpc(
            &cookie,
            "voice.text",
            json!({"text": "мне сейчас слишком громко и нужно немного тишины"}),
        )
        .await;

    until("player changed by chat tools", async || {
        read("player.now")["volume"] == 30 && read("player.now")["playing"] == false
    })
    .await;
    until("reply finished", async || {
        read("voice.reply")["done"] == true
            && read("voice.reply")["text"] == "Сделала потише и поставила на паузу."
    })
    .await;
    assert_eq!(read("voice.reply")["marks"].as_array().unwrap().len(), 2);
    until("island chat done", async || {
        read("voice.island")["view"]["kind"] == "chat"
            && read("voice.island")["view"]["phase"] == "done"
    })
    .await;
    assert_eq!(read("voice.chat")["busy"], false);
    assert_eq!(read("voice.chat")["phase"], "done");
    until("history recorded", async || {
        read("voice.history")[0]["result"] == "replied"
    })
    .await;
    assert_eq!(
        read("voice.history")[0]["reply"]["marks"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    let sent_body = bodies.lock().unwrap()[0].clone();
    assert_eq!(sent_body["context"]["now_playing"]["title"], "Один");
    assert_eq!(sent_body["context"]["page"], "");

    until("undo offered", async || read("voice.undo") != Value::Null).await;
    let undo_id = read("voice.undo")["id"].as_str().unwrap().to_owned();
    let undone = fixture
        .rpc(&cookie, "voice.undo", json!({"id": undo_id}))
        .await;
    assert_eq!(undone, true);
    until("player restored by undo", async || {
        read("player.now")["volume"] == 50 && read("player.now")["playing"] == true
    })
    .await;

    fixture
        .rpc(
            &cookie,
            "voice.text",
            json!({"text": "расскажи мне длинную историю о музыке"}),
        )
        .await;
    until("second turn streaming", async || {
        read("voice.reply")["text"] == "Думаю..." && read("voice.chat")["busy"] == true
    })
    .await;
    fixture.rpc(&cookie, "voice.chat_cancel", Value::Null).await;
    until("chat stopped", async || read("voice.chat")["busy"] == false).await;
    assert!(
        tokio::time::timeout(Duration::from_secs(30), closed.notified())
            .await
            .is_ok()
    );
}
