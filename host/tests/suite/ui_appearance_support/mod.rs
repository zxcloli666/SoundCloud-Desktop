use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};
use scd_wallpaper::{DesktopReader, Reading, WALLPAPER_EXTENSIONS};
use serde_json::json;
use sha2::{Digest, Sha256};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::task::JoinHandle;

pub const PNG: &[u8] = &[
    137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0, 0, 1, 8, 6, 0,
    0, 0, 31, 21, 196, 137, 0, 0, 0, 13, 73, 68, 65, 84, 120, 156, 99, 248, 207, 192, 240, 31, 0,
    5, 0, 1, 255, 137, 153, 61, 29, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130,
];

const REV: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for b in digest {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

pub fn seed_thumb(dir: &std::path::Path, url: &str) {
    let key = sha256_hex(url.as_bytes());
    let folder = dir.join("images").join(&key[..2]);
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join(key), PNG).unwrap();
}

#[derive(Clone)]
pub struct FakeDesktop {
    path: Arc<Mutex<Option<PathBuf>>>,
}

impl FakeDesktop {
    pub fn new(path: Option<PathBuf>) -> Self {
        Self {
            path: Arc::new(Mutex::new(path)),
        }
    }

    #[allow(dead_code)]
    pub fn set(&self, path: Option<PathBuf>) {
        *self.path.lock().unwrap() = path;
    }
}

impl DesktopReader for FakeDesktop {
    fn current(&self) -> Reading {
        let path = self.path.lock().unwrap().clone();
        Box::pin(async move { path })
    }

    fn formats(&self) -> &'static [&'static str] {
        &WALLPAPER_EXTENSIONS
    }
}

pub struct MockServer {
    pub base: String,
    #[allow(dead_code)]
    pub search_hits: Arc<AtomicUsize>,
    task: JoinHandle<()>,
}

impl Drop for MockServer {
    fn drop(&mut self) {
        self.task.abort();
    }
}

impl MockServer {
    pub async fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let css = b"body { --accent: #ff5500; }".to_vec();
        let css_sha = sha256_hex(&css);
        let prev_sha = sha256_hex(PNG);
        let index = json!({
            "schema": 1,
            "generated": "2026-12-01T00:00:00Z",
            "rev": REV,
            "themes": [
                {
                    "id": "bonbon",
                    "rev": REV,
                    "name": "Bonbon",
                    "description": { "en": "Soft candy look", "ru": "Myagkiy stil" },
                    "version": "1.2.0",
                    "author": { "name": "Mina", "github": "mina" },
                    "license": "MIT",
                    "minApp": "0.1.0",
                    "accent": "#ff77aa",
                    "background": "#120d14",
                    "font": "manrope",
                    "scheme": "dark",
                    "updated": "2026-12-02",
                    "hash": css_sha,
                    "size": css.len(),
                    "preview": { "path": "preview.png", "sha256": prev_sha, "size": PNG.len(), "width": 1200, "height": 750 },
                    "css": { "path": "theme.css", "sha256": css_sha, "size": css.len() },
                    "assets": []
                },
                {
                    "id": "future-theme",
                    "rev": REV,
                    "name": "Future",
                    "description": { "en": "Needs newer app" },
                    "version": "2.0.0",
                    "author": { "name": "Dev" },
                    "license": "MIT",
                    "minApp": "99.0.0",
                    "updated": "2026-12-01",
                    "hash": css_sha,
                    "size": css.len(),
                    "preview": { "path": "preview.png", "sha256": prev_sha, "size": PNG.len(), "width": 1200, "height": 750 },
                    "css": { "path": "theme.css", "sha256": css_sha, "size": css.len() },
                    "assets": []
                }
            ],
            "revoked": []
        })
        .to_string()
        .into_bytes();

        let search_hits = Arc::new(AtomicUsize::new(0));
        let hits = search_hits.clone();
        let task = tokio::spawn(async move {
            while let Ok((mut socket, _)) = listener.accept().await {
                let index = index.clone();
                let css = css.clone();
                let hits = hits.clone();
                tokio::spawn(async move {
                    let mut raw = Vec::new();
                    let mut buf = [0u8; 4096];
                    while !raw.windows(4).any(|w| w == b"\r\n\r\n") {
                        let n = socket.read(&mut buf).await.unwrap_or(0);
                        if n == 0 {
                            break;
                        }
                        raw.extend_from_slice(&buf[..n]);
                    }
                    let text = String::from_utf8_lossy(&raw);
                    let path = text
                        .lines()
                        .next()
                        .and_then(|l| l.split_whitespace().nth(1))
                        .unwrap_or("/");
                    let mut headers = HashMap::new();
                    for line in text.lines().skip(1) {
                        if let Some((k, v)) = line.split_once(':') {
                            headers.insert(k.trim().to_ascii_lowercase(), v.trim().to_owned());
                        }
                    }
                    let target = headers
                        .get("x-target")
                        .and_then(|v| BASE64.decode(v.as_bytes()).ok())
                        .and_then(|b| String::from_utf8(b).ok())
                        .unwrap_or_default();
                    let (status, ct, body) = if path.ends_with("/index.json") {
                        (200, "application/json", index)
                    } else if path.ends_with("/preview.png") {
                        (200, "image/png", PNG.to_vec())
                    } else if path.ends_with("/theme.css") {
                        (200, "text/css", css)
                    } else if target.contains("wallhaven.cc/api/v1/search") {
                        hits.fetch_add(1, Ordering::SeqCst);
                        let page = if target.contains("page=2") { 2 } else { 1 };
                        let id = format!("wh-{page}");
                        let body = json!({
                            "data": [{
                                "id": id,
                                "path": format!("https://w.wallhaven.cc/full/{id}.png"),
                                "resolution": "1920x1080",
                                "thumbs": { "small": format!("https://th.wallhaven.cc/small/{id}.jpg") }
                            }],
                            "meta": { "last_page": 2 }
                        })
                        .to_string()
                        .into_bytes();
                        (200, "application/json", body)
                    } else if target.contains("fail.invalid") {
                        (500, "text/plain", b"fail".to_vec())
                    } else {
                        (200, "image/png", PNG.to_vec())
                    };
                    let head = format!(
                        "HTTP/1.1 {status} OK\r\ncontent-type: {ct}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
                        body.len()
                    );
                    let _ = socket.write_all(head.as_bytes()).await;
                    let _ = socket.write_all(&body).await;
                });
            }
        });
        Self {
            base: format!("http://{addr}"),
            search_hits,
            task,
        }
    }
}
