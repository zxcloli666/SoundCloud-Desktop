#![allow(dead_code)]

use std::collections::HashMap;
use std::f32::consts::TAU;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

const RATE: u32 = 22_050;
const USER_JSON: &str = r#"{"id":7,"urn":"soundcloud:users:7","username":"tester"}"#;
const LYRICS_JSON: &str = r#"{"syncedLrc":"[00:00.00]first line\n[00:01.00]second line\n[00:05.00]third line","plainText":null,"source":"lrclib","status":"found"}"#;
const ORANGE_PNG: &[u8] = &[
    137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 16, 0, 0, 0, 16, 8, 6,
    0, 0, 0, 31, 243, 255, 97, 0, 0, 0, 25, 73, 68, 65, 84, 120, 156, 99, 248, 31, 202, 240, 159,
    18, 204, 48, 106, 192, 168, 1, 163, 6, 12, 23, 3, 0, 13, 103, 83, 31, 148, 237, 154, 240, 0, 0,
    0, 0, 73, 69, 78, 68, 174, 66, 96, 130,
];

#[derive(Clone, Debug)]
pub struct Hit {
    pub method: String,
    pub path: String,
    pub body: String,
}

#[derive(Clone)]
pub struct MediaServer {
    pub base: String,
    hits: Arc<Mutex<Vec<Hit>>>,
}

impl MediaServer {
    pub async fn start(durations: &[(i64, f32)], related_ids: &[i64]) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let hits = Arc::new(Mutex::new(Vec::new()));
        let rows = Arc::new(AtomicU64::new(0));
        let wavs: Arc<HashMap<i64, Vec<u8>>> = Arc::new(
            durations
                .iter()
                .map(|&(id, secs)| (id, wav(secs)))
                .collect(),
        );
        let related: Arc<String> = Arc::new(
            json!({
                "collection": related_ids
                    .iter()
                    .map(|&id| {
                        let secs = durations
                            .iter()
                            .find_map(|&(k, s)| (k == id).then_some(s))
                            .unwrap_or(3.0);
                        track_json(&base, id, secs)
                    })
                    .collect::<Vec<_>>(),
            })
            .to_string(),
        );
        let hits_bg = hits.clone();
        tokio::spawn(async move {
            while let Ok((socket, _)) = listener.accept().await {
                let h = hits_bg.clone();
                let r = rows.clone();
                let w = wavs.clone();
                let rel = related.clone();
                tokio::spawn(async move {
                    serve(socket, h, r, w, rel).await;
                });
            }
        });
        Self { base, hits }
    }

    pub fn hits(&self) -> Vec<Hit> {
        self.hits
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    pub fn count_prefix(&self, prefix: &str) -> usize {
        self.hits()
            .into_iter()
            .filter(|h| h.path.starts_with(prefix))
            .count()
    }

    pub fn hits_exact(&self, method: &str, path: &str) -> Vec<Hit> {
        self.hits()
            .into_iter()
            .filter(|h| h.method == method && h.path.split('?').next() == Some(path))
            .collect()
    }
}

async fn serve(
    mut socket: TcpStream,
    hits: Arc<Mutex<Vec<Hit>>>,
    rows: Arc<AtomicU64>,
    wavs: Arc<HashMap<i64, Vec<u8>>>,
    related: Arc<String>,
) {
    let Some(hit) = read_hit(&mut socket).await else {
        return;
    };
    hits.lock()
        .unwrap_or_else(PoisonError::into_inner)
        .push(hit.clone());
    let path = hit.path.split('?').next().unwrap_or_default();
    let (status, ctype, extra, body): (u16, &str, Vec<(&str, String)>, Vec<u8>) = if let Some(rest) =
        path.strip_prefix("/tracks/")
        && rest.ends_with("/stream")
    {
        let id = digits(rest.trim_end_matches("/stream"));
        (
            307,
            "text/plain",
            vec![("location", format!("/audio/{id}"))],
            Vec::new(),
        )
    } else if let Some(rest) = path.strip_prefix("/tracks/")
        && rest.ends_with("/related")
    {
        (200, "application/json", vec![], related.as_bytes().to_vec())
    } else if let Some(id_str) = path.strip_prefix("/audio/") {
        let id: i64 = id_str.parse().unwrap_or(1);
        let bytes = wavs.get(&id).cloned().unwrap_or_else(|| wav(3.0));
        (
            200,
            "audio/wav",
            vec![("x-audio-quality", "hq".into())],
            bytes,
        )
    } else if path.starts_with("/covers") {
        (200, "image/png", vec![], ORANGE_PNG.to_vec())
    } else if path.starts_with("/lyrics/") && !path.ends_with("/own") {
        (
            200,
            "application/json",
            vec![],
            LYRICS_JSON.as_bytes().to_vec(),
        )
    } else if path.starts_with("/video/") {
        (200, "video/mp4", vec![], b"ftyp".repeat(256))
    } else if path.ends_with("/validate-token") {
        (
            200,
            "application/json",
            vec![],
            br#"{"valid":true,"user_name":"tester"}"#.to_vec(),
        )
    } else if path.ends_with("/submit-listens") {
        (
            200,
            "application/json",
            vec![],
            br#"{"status":"ok"}"#.to_vec(),
        )
    } else if path == "/me" {
        (
            200,
            "application/json",
            vec![],
            USER_JSON.as_bytes().to_vec(),
        )
    } else if path == "/me/subscription" {
        (
            200,
            "application/json",
            vec![],
            br#"{"premium":true}"#.to_vec(),
        )
    } else if path == "/history" && hit.method == "POST" {
        let id = rows.fetch_add(1, Ordering::Relaxed) + 1;
        (
            200,
            "application/json",
            vec![],
            format!(r#"{{"id":"h{id}"}}"#).into_bytes(),
        )
    } else {
        (200, "application/json", vec![], b"{}".to_vec())
    };
    let mut head = format!(
        "HTTP/1.1 {status} OK\r\ncontent-type: {ctype}\r\ncontent-length: {}\r\nconnection: close\r\n",
        body.len()
    );
    for (k, v) in extra {
        head.push_str(&format!("{k}: {v}\r\n"));
    }
    head.push_str("\r\n");
    let _ = socket.write_all(head.as_bytes()).await;
    let _ = socket.write_all(&body).await;
    let _ = socket.shutdown().await;
}

async fn read_hit(socket: &mut TcpStream) -> Option<Hit> {
    let mut raw = Vec::new();
    let mut buf = [0u8; 4096];
    let head_end = loop {
        if let Some(pos) = raw.windows(4).position(|w| w == b"\r\n\r\n") {
            break pos + 4;
        }
        let n = socket.read(&mut buf).await.ok()?;
        if n == 0 {
            return None;
        }
        raw.extend_from_slice(&buf[..n]);
    };
    let head = String::from_utf8_lossy(&raw[..head_end]).into_owned();
    let mut lines = head.lines();
    let first = lines.next()?;
    let mut parts = first.split_whitespace();
    let method = parts.next()?.to_owned();
    let path = parts.next()?.to_owned();
    let len = lines
        .find_map(|line| {
            let (k, v) = line.split_once(':')?;
            k.eq_ignore_ascii_case("content-length")
                .then(|| v.trim().parse::<usize>().ok())
                .flatten()
        })
        .unwrap_or(0);
    while raw.len() < head_end + len {
        let n = socket.read(&mut buf).await.ok()?;
        if n == 0 {
            break;
        }
        raw.extend_from_slice(&buf[..n]);
    }
    let body = String::from_utf8_lossy(&raw[head_end..raw.len().min(head_end + len)]).into_owned();
    Some(Hit { method, path, body })
}

fn digits(raw: &str) -> i64 {
    let tail: String = raw.chars().rev().take_while(char::is_ascii_digit).collect();
    tail.chars().rev().collect::<String>().parse().unwrap_or(1)
}

pub fn wav(seconds: f32) -> Vec<u8> {
    let frames = (RATE as f32 * seconds).round() as usize;
    let data = frames * 2;
    let mut out = Vec::with_capacity(44 + data);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data as u32).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&RATE.to_le_bytes());
    out.extend_from_slice(&(RATE * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&(data as u32).to_le_bytes());
    for i in 0..frames {
        let s = ((i as f32 / RATE as f32) * 440.0 * TAU).sin() * 0.25;
        out.extend_from_slice(&((s * i16::MAX as f32) as i16).to_le_bytes());
    }
    out
}

pub fn urn(id: i64) -> String {
    format!("soundcloud:tracks:{id}")
}

pub fn track_json(base: &str, id: i64, seconds: f32) -> Value {
    json!({
        "id": id,
        "urn": urn(id),
        "title": format!("Song {id}"),
        "duration": (seconds * 1000.0) as u64,
        "artwork_url": format!("https://i1.sndcdn.com/artworks-{id}-large.png"),
        "user": { "id": 7, "urn": "soundcloud:users:7", "username": "tester" },
        "videos": [{
            "kind": "clip",
            "url": format!("{base}/video/{id}.mp4"),
            "offsetMs": 0,
            "loop": true,
        }],
    })
}
