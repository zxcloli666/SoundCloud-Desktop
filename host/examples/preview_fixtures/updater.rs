use std::net::Ipv4Addr;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use scd_updater::testing::{RecordingRunner, TestKey};
use scd_updater::{InstallKind, UpdaterConfig};
use serde_json::json;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::task::JoinHandle;

const PAYLOAD_BYTES: usize = 4 * 1024 * 1024;
const CHUNK_BYTES: usize = 512 * 1024;

pub struct UpdaterFixture {
    pub base: String,
    key: TestKey,
    runner: Arc<RecordingRunner>,
    task: JoinHandle<()>,
}

impl Drop for UpdaterFixture {
    fn drop(&mut self) {
        self.task.abort();
    }
}

impl UpdaterFixture {
    pub fn config(&self, root: &Path) -> UpdaterConfig {
        UpdaterConfig {
            manifests: vec![format!("{}/latest.json", self.base)],
            release: Some(format!("{}/release-ru", self.base)),
            release_en: Some(format!("{}/release-en", self.base)),
            mirror: format!("{}/mirror", self.base),
            pubkey: Some(self.key.pubkey()),
            every: None,
            kind: Some(InstallKind::MacApp),
            exe: Some(root.join("SoundCloud.app/Contents/MacOS/soundcloud-desktop")),
            args: vec!["--preview".to_owned()],
            runner: self.runner.clone(),
            initial_skipped: None,
            on_skip: None,
        }
    }
}

pub async fn start_updater() -> UpdaterFixture {
    let key = TestKey::new(7);
    let payload = vec![0x5Au8; PAYLOAD_BYTES];
    let sig = key.sign(
        &payload,
        "timestamp:1765000000\tfile:soundcloud-desktop.app.tar.gz\tversion:9.9.0",
    );
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let base = format!("http://127.0.0.1:{port}");
    let manifest = json!({
        "version": "9.9.0",
        "pub_date": "2026-12-05T12:00:00Z",
        "url": format!("{base}/files/app.tar.gz"),
        "signature": sig
    })
    .to_string();
    let rel = |body: &str| {
        json!({
            "tag_name": "v9.9.0",
            "name": "SoundCloud Desktop 9.9.0",
            "body": body,
            "html_url": "https://github.com/zxcloli666/SoundCloud-Desktop/releases/tag/v9.9.0",
            "published_at": "2026-12-05T12:00:00Z",
            "assets": [{ "name": "SoundCloud_9.9.0.dmg", "browser_download_url": format!("{base}/files/app.tar.gz"), "size": PAYLOAD_BYTES }]
        })
        .to_string()
    };
    let ru = rel(
        "### Что нового\n- Новый нативный экран входа с QR-кодом и быстрым переносом сессии\n- Улучшенная диагностика сети с проверкой маршрутов и скорости\n- Автоматическое переключение на резервный сервер при сбоях\n\n> [!NOTE]\n> Обновление скачивается в фоне и проверяет цифровую подпись перед установкой.",
    );
    let en = rel(
        "### What's New\n- Native sign-in flow with QR code login and instant session transfer\n- Redesigned network diagnostics with route health and speed probes\n- Automatic failover banner and reserve server switching during outages\n\n> [!NOTE]\n> Updates download in the background and verify the cryptographic signature before installing.",
    );
    let shared = Arc::new((manifest, ru, en, payload));
    let task = tokio::spawn(async move {
        loop {
            let Ok((mut stream, _)) = listener.accept().await else {
                return;
            };
            let shared = Arc::clone(&shared);
            tokio::spawn(async move {
                let mut buf = [0u8; 2048];
                let n = stream.read(&mut buf).await.unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]);
                let path = req
                    .lines()
                    .next()
                    .and_then(|l| l.split_whitespace().nth(1))
                    .unwrap_or("");
                match path {
                    "/latest.json" => write_json(&mut stream, &shared.0).await,
                    "/release-ru" => write_json(&mut stream, &shared.1).await,
                    "/release-en" => write_json(&mut stream, &shared.2).await,
                    "/files/app.tar.gz" => {
                        let head = format!(
                            "HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                            shared.3.len()
                        );
                        if stream.write_all(head.as_bytes()).await.is_err() {
                            return;
                        }
                        for chunk in shared.3.chunks(CHUNK_BYTES) {
                            if stream.write_all(chunk).await.is_err() {
                                return;
                            }
                            let _ = stream.flush().await;
                            tokio::time::sleep(Duration::from_millis(120)).await;
                        }
                    }
                    _ => {
                        let _ = stream
                            .write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
                            .await;
                    }
                }
            });
        }
    });
    UpdaterFixture {
        base,
        key,
        runner: Arc::new(RecordingRunner::default()),
        task,
    }
}

async fn write_json(stream: &mut tokio::net::TcpStream, body: &str) {
    let head = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(head.as_bytes()).await;
    let _ = stream.write_all(body.as_bytes()).await;
}
