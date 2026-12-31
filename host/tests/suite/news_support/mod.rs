use std::collections::HashMap;
use std::net::Ipv4Addr;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use chrono::{Duration as ChronoDuration, SecondsFormat, Utc};
use reqwest::{Client, StatusCode};
use sc_api::testing::{Server, endpoints};
use sc_app::{PortError, Window};
use scd_host::{Host, Setup};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

use crate::common::{answer, bases};

pub const REV: &str = "07bf2870204de17e0246aa1e2fd66bb6c3f7879c";
pub const WEBP_BYTES: &[u8] = &[
    b'R', b'I', b'F', b'F', 20, 0, 0, 0, b'W', b'E', b'B', b'P', b'V', b'P', b'8', b'L', 8, 0, 0,
    0, 0x2f, 0, 0, 0, 0, 0, 0, 0,
];

struct DummyWindow;

impl Window for DummyWindow {
    fn minimize(&self) -> Result<(), PortError> {
        Ok(())
    }
    fn toggle_maximize(&self) -> Result<(), PortError> {
        Ok(())
    }
    fn close(&self) -> Result<(), PortError> {
        Ok(())
    }
    fn start_drag(&self) -> Result<(), PortError> {
        Ok(())
    }
    fn set_fullscreen(&self, _: bool) -> Result<(), PortError> {
        Ok(())
    }
    fn is_fullscreen(&self) -> Result<bool, PortError> {
        Ok(false)
    }
}

struct OwnedRuntime(Option<tokio::runtime::Runtime>);

impl Drop for OwnedRuntime {
    fn drop(&mut self) {
        if let Some(runtime) = self.0.take() {
            let _ = std::thread::spawn(move || drop(runtime)).join();
        }
    }
}

pub struct RestartHost {
    pub host: Host,
    pub _api: Server,
    pub base: String,
    _runtime: OwnedRuntime,
}

pub fn sha(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

pub async fn start_news_server() -> (String, String, tokio::task::JoinHandle<()>) {
    let webp_sha = sha(WEBP_BYTES);
    let now = Utc::now();
    let generated = now.to_rfc3339_opts(SecondsFormat::Secs, true);
    let chat_at = (now - ChronoDuration::days(2)).to_rfc3339_opts(SecondsFormat::Secs, true);
    let launch_at = (now - ChronoDuration::days(1)).to_rfc3339_opts(SecondsFormat::Secs, true);
    let banner_at = (now - ChronoDuration::hours(12)).to_rfc3339_opts(SecondsFormat::Secs, true);
    let index = json!({
        "schema": 1,
        "generated": generated,
        "rev": REV,
        "items": [
            {
                "id": "chat-update",
                "rev": REV,
                "hash": sha(b"chat-update-v1"),
                "kind": "chat",
                "publishedAt": chat_at,
                "priority": 0,
                "style": { "accent": "sky", "tone": "feature" },
                "text": {
                    "en": {
                        "title": "Chat update",
                        "summary": "Short summary",
                        "body": "## Details\n\nNew **features** are live."
                    }
                },
                "media": [],
                "actions": [{
                    "id": "open-home",
                    "style": "primary",
                    "label": { "en": "Open Home" },
                    "type": "route",
                    "target": "page",
                    "page": "home"
                }]
            },
            {
                "id": "launch-hero",
                "rev": REV,
                "hash": sha(b"launch-hero-v1"),
                "kind": "announce",
                "alsoInChat": true,
                "publishedAt": launch_at,
                "priority": 40,
                "style": { "accent": "#7aa2ff", "tone": "promo", "dismissible": true },
                "text": {
                    "en": {
                        "title": "Big launch",
                        "body": "Welcome to the new release.",
                        "badge": "Launch"
                    }
                },
                "media": [{
                    "path": "media/hero.webp",
                    "sha256": webp_sha,
                    "size": WEBP_BYTES.len(),
                    "width": 640,
                    "height": 360,
                    "role": "hero",
                    "alt": { "en": "Hero image" }
                }],
                "actions": []
            },
            {
                "id": "outage-banner",
                "rev": REV,
                "hash": sha(b"outage-banner-v1"),
                "kind": "banner",
                "alsoInChat": false,
                "publishedAt": banner_at,
                "priority": 80,
                "style": { "accent": "amber", "tone": "warning", "dismissible": true },
                "text": {
                    "en": {
                        "title": "Join Discord",
                        "body": "Live updates in our Discord."
                    }
                },
                "media": [],
                "actions": [{
                    "id": "join-discord",
                    "style": "primary",
                    "label": { "en": "Join Discord" },
                    "type": "link",
                    "url": "https://discord.gg/xQcGBP8fGG"
                }]
            }
        ],
        "revoked": []
    });

    let mut map: HashMap<String, Vec<u8>> = HashMap::new();
    map.insert(
        "/refs/heads/news-dist/v1/index.json".to_owned(),
        serde_json::to_vec(&index).unwrap(),
    );
    map.insert(
        format!("/{REV}/news/launch-hero/media/hero.webp"),
        WEBP_BYTES.to_vec(),
    );
    let files = Arc::new(Mutex::new(map));

    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let task = tokio::spawn(async move {
        loop {
            let Ok((mut stream, _)) = listener.accept().await else {
                return;
            };
            let files = Arc::clone(&files);
            tokio::spawn(async move {
                let mut buf = [0u8; 2048];
                let n = stream.read(&mut buf).await.unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]);
                let path = req
                    .lines()
                    .next()
                    .and_then(|line| line.split_whitespace().nth(1))
                    .unwrap_or("");
                let body = files.lock().unwrap().get(path).cloned();
                match body {
                    Some(bytes) => {
                        let head = format!(
                            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                            bytes.len()
                        );
                        let _ = stream.write_all(head.as_bytes()).await;
                        let _ = stream.write_all(&bytes).await;
                    }
                    None => {
                        let _ = stream
                            .write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
                            .await;
                    }
                }
            });
        }
    });
    (format!("http://127.0.0.1:{port}"), webp_sha, task)
}

pub async fn start_host_in(dir: &Path, news_base: &str) -> RestartHost {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(4)
        .enable_all()
        .build()
        .unwrap();
    let (api, closed) = runtime
        .spawn(async { (Server::start(answer).await, Server::closed().await) })
        .await
        .unwrap();
    let mut setup = Setup::in_dir(dir);
    setup.api = endpoints(&api.base, &api.base, &closed);
    setup.bases = bases(&api.base);
    setup.images_upstream = closed.clone();
    setup.news.raw_base = news_base.to_owned();
    setup.news.startup_delay = Duration::from_secs(3600);
    setup.pay.base = closed.clone();
    setup.silent = true;
    setup.scrobble = sc_scrobble::Endpoints {
        lastfm_api: closed.clone(),
        lastfm_auth_page: closed.clone(),
        listenbrainz_api: closed.clone(),
        listenbrainz_site: closed,
    };
    let host = runtime
        .spawn(async move {
            Host::start(setup, Arc::new(DummyWindow), None)
                .await
                .unwrap()
        })
        .await
        .unwrap();
    let url = host.issue_url();
    let base = url.split_once("/#t=").unwrap().0.to_owned();
    RestartHost {
        host,
        _api: api,
        base,
        _runtime: OwnedRuntime(Some(runtime)),
    }
}

pub async fn login_cookie(client: &Client, host: &Host, base: &str) -> String {
    let url = host.issue_url();
    let token = url.split_once("/#t=").unwrap().1;
    let resp = client
        .post(format!("{base}/auth"))
        .json(&json!({ "token": token }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::NO_CONTENT);
    resp.headers()["set-cookie"]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_owned()
}

pub async fn rpc_call(
    client: &Client,
    base: &str,
    cookie: &str,
    method: &str,
    args: Value,
) -> Value {
    let resp = client
        .post(format!("{base}/rpc/{method}"))
        .header("cookie", cookie)
        .json(&args)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK, "{method}");
    resp.json().await.unwrap()
}
