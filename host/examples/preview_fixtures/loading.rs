use std::fs;
use std::path::Path;
use std::sync::OnceLock;
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

use super::{seeds, tracks};

const FIRST_PART: f64 = 0.47;
const DRIP_BYTES: usize = 256;
const DRIP_EVERY: Duration = Duration::from_millis(400);

static BASE: OnceLock<String> = OnceLock::new();

pub fn enabled() -> bool {
    std::env::var("SCD_PREVIEW_LOADING").ok().as_deref() == Some("1")
}

pub fn seed_profile(root: &Path) {
    if !enabled() {
        return;
    }
    let Some(urn) = tracks()[0]["urn"].as_str().map(str::to_owned) else {
        return;
    };
    let file = format!("{}.audio", urn.replace(':', "_"));
    for dir in ["audio_liked", "audio", "audio_incoming"] {
        let _ = fs::remove_file(root.join("cache").join(dir).join(&file));
    }
}

pub async fn start() {
    if !enabled() {
        return;
    }
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let _ = BASE.set(format!("http://{}", listener.local_addr().unwrap()));
    tokio::spawn(async move {
        while let Ok((socket, _)) = listener.accept().await {
            tokio::spawn(drip(socket));
        }
    });
}

pub fn stream_location(id: &str) -> Option<String> {
    let first = tracks().first()?["id"].as_u64()?.to_string();
    let base = BASE.get()?;
    (id.rsplit([':', 'A']).next() == Some(first.as_str())).then(|| format!("{base}/audio/{id}"))
}

async fn drip(mut socket: TcpStream) {
    let mut head = Vec::new();
    let mut buf = [0u8; 2048];
    while !head.windows(4).any(|w| w == b"\r\n\r\n") {
        match socket.read(&mut buf).await {
            Ok(0) | Err(_) => return,
            Ok(n) => head.extend_from_slice(&buf[..n]),
        }
    }
    let line = String::from_utf8_lossy(&head);
    let id = line
        .split_whitespace()
        .nth(1)
        .and_then(|path| path.strip_prefix("/audio/"))
        .unwrap_or_default();
    let body = seeds::audio_reply(id).body.into_bytes();
    let reply = format!(
        "HTTP/1.1 200 OK\r\ncontent-type: audio/wav\r\ncontent-length: {}\r\nx-audio-quality: hq\r\n\r\n",
        body.len()
    );
    let mut sent = (body.len() as f64 * FIRST_PART) as usize;
    if socket.write_all(reply.as_bytes()).await.is_err()
        || socket.write_all(&body[..sent]).await.is_err()
    {
        return;
    }
    while sent < body.len() {
        tokio::time::sleep(DRIP_EVERY).await;
        let end = (sent + DRIP_BYTES).min(body.len());
        if socket.write_all(&body[sent..end]).await.is_err() {
            return;
        }
        sent = end;
    }
}
