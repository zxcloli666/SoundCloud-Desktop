use std::collections::HashMap;
use std::net::Ipv4Addr;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::json;
use sha2::{Digest, Sha256};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::task::AbortHandle;

const REV: &str = "07bf2870204de17e0246aa1e2fd66bb6c3f7879c";
const HERO_WEBP: &[u8] = include_bytes!("../../../ui/src/assets/backdrops/aurora.tile.webp");

pub struct NewsPreviewServer {
    pub base: String,
    task: AbortHandle,
}

impl Drop for NewsPreviewServer {
    fn drop(&mut self) {
        self.task.abort();
    }
}

fn sha(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

fn now_iso() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(1_796_000_000);
    chrono::DateTime::from_timestamp(secs.saturating_sub(3600), 0)
        .map(|dt| dt.format("%Y-%m-%dT%H:%M:%SZ").to_string())
        .unwrap_or_else(|| "2026-12-06T12:00:00Z".to_owned())
}

pub async fn start_news_server() -> NewsPreviewServer {
    let hero_sha = sha(HERO_WEBP);
    let published = now_iso();
    let index = json!({
        "schema": 1,
        "generated": published,
        "rev": REV,
        "items": [
            {
                "id": "together-preview-2026",
                "rev": REV,
                "hash": sha(b"together-preview-2026-v1"),
                "kind": "announce",
                "alsoInChat": true,
                "publishedAt": published,
                "priority": 90,
                "style": { "accent": "violet", "tone": "feature", "dismissible": true },
                "text": {
                    "en": {
                        "title": "Listening rooms are live",
                        "summary": "Start a shared room and stay in sync with friends in real time.",
                        "badge": "New",
                        "body": "## Listen together\n\nOpen a private room by code or browse open rooms from the player bar.\n\n- Real-time clock sync with zero stutter\n- Custom room backdrops and host controls\n- Works cleanly in the background"
                    },
                    "ru": {
                        "title": "Комнаты совместного прослушивания",
                        "summary": "Создайте общую комнату и слушайте треки синхронно с друзьями.",
                        "badge": "Новое",
                        "body": "## Слушаем вместе\n\nСоздайте приватную комнату по коду или зайдите в открытую прямо из плеера.\n\n- Точная синхронизация треков\n- Фоны комнат и управление ведущего\n- Работает в фоне без лишних рендеров"
                    }
                },
                "media": [{
                    "path": "media/hero.webp",
                    "sha256": hero_sha,
                    "size": HERO_WEBP.len(),
                    "width": 640,
                    "height": 360,
                    "role": "hero",
                    "alt": { "en": "Listening rooms preview", "ru": "Комнаты прослушивания" }
                }],
                "actions": [
                    {
                        "id": "open-rooms",
                        "style": "primary",
                        "label": { "en": "Browse open rooms", "ru": "Открытые комнаты" },
                        "type": "route",
                        "target": "room",
                        "openList": true
                    },
                    {
                        "id": "join-discord",
                        "style": "secondary",
                        "label": { "en": "Community Discord", "ru": "Наш Discord" },
                        "type": "link",
                        "url": "https://discord.gg/xQcGBP8fGG"
                    }
                ]
            },
            {
                "id": "sync-tip-banner",
                "rev": REV,
                "hash": sha(b"sync-tip-banner-v1"),
                "kind": "banner",
                "alsoInChat": false,
                "publishedAt": published,
                "priority": 60,
                "style": { "accent": "amber", "tone": "info", "dismissible": true },
                "text": {
                    "en": {
                        "title": "Room crossfade controls",
                        "summary": "Guests can keep their own crossfade or follow the host.",
                        "body": "Switch between **Mine** and **Host's** crossfade anytime in the live room popover."
                    },
                    "ru": {
                        "title": "Кроссфейд в комнатах",
                        "summary": "Гости могут выбрать свой кроссфейд или следовать за хостом.",
                        "body": "Переключайте **Мой** и **Хоста** в окне активной комнаты."
                    }
                },
                "media": [],
                "actions": [{
                    "id": "open-settings",
                    "style": "primary",
                    "label": { "en": "Audio settings", "ru": "Настройки звука" },
                    "type": "route",
                    "target": "setting",
                    "category": "audio"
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
        format!("/{REV}/news/together-preview-2026/media/hero.webp"),
        HERO_WEBP.to_vec(),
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
                            .write_all(
                                b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                            )
                            .await;
                    }
                }
            });
        }
    })
    .abort_handle();

    NewsPreviewServer {
        base: format!("http://127.0.0.1:{port}"),
        task,
    }
}
