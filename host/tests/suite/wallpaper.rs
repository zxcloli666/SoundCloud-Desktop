use crate::common;

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};
use common::{eventually, next_slice, slice, subscribe};
use reqwest::StatusCode;
use sc_app::WindowState;
use scd_dialogs::{DialogMode, DialogRunner, DialogSpec, DialogsConfig};
use scd_wallpaper::{
    DesktopReader, LIST_KEY, MEDIA_ROUTE, Reading, SEARCH_FAMILY, STATE_KEY, WALLPAPER_EXTENSIONS,
    WallpaperConfig, WallpaperSearchQuery, WallpaperSource,
};
use serde_json::json;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::task::JoinHandle;

const RED_PNG: &[u8] = &[
    137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0, 0, 1, 8, 6, 0,
    0, 0, 31, 21, 196, 137, 0, 0, 0, 13, 73, 68, 65, 84, 120, 156, 99, 248, 207, 192, 240, 31, 0,
    5, 0, 1, 255, 137, 153, 61, 29, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130,
];

const BLUE_PNG: &[u8] = &[
    137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0, 0, 1, 8, 6, 0,
    0, 0, 31, 21, 196, 137, 0, 0, 0, 13, 73, 68, 65, 84, 120, 156, 99, 96, 96, 248, 255, 31, 0, 3,
    4, 1, 255, 111, 22, 224, 58, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130,
];

#[derive(Clone, Default)]
struct NativeDialog {
    answer: Arc<Mutex<Vec<PathBuf>>>,
    seen: Arc<Mutex<Vec<DialogSpec>>>,
}

impl NativeDialog {
    fn runner(&self) -> DialogRunner {
        let dialog = self.clone();
        Arc::new(move |spec| {
            dialog.seen.lock().unwrap().push(spec);
            let answer = std::mem::take(&mut *dialog.answer.lock().unwrap());
            Box::pin(async move { Ok(answer) })
        })
    }
}

#[derive(Clone)]
struct FakeDesktop {
    path: Arc<Mutex<Option<PathBuf>>>,
}

impl FakeDesktop {
    fn new(path: Option<PathBuf>) -> Self {
        Self {
            path: Arc::new(Mutex::new(path)),
        }
    }

    fn set(&self, path: Option<PathBuf>) {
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

struct Relay {
    url: String,
    targets: Arc<Mutex<Vec<String>>>,
    task: JoinHandle<()>,
}

impl Drop for Relay {
    fn drop(&mut self) {
        self.task.abort();
    }
}

impl Relay {
    async fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let targets = Arc::new(Mutex::new(Vec::new()));
        let seen = Arc::clone(&targets);
        let task = tokio::spawn(async move {
            while let Ok((mut socket, _)) = listener.accept().await {
                let seen = Arc::clone(&seen);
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
                    seen.lock().unwrap().push(target.clone());
                    let (ct, body) = if target.contains("wallhaven.cc/api/v1/search") {
                        (
                            "application/json",
                            json!({
                                "data": [
                                    {
                                        "id": "host1",
                                        "path": "https://w.wallhaven.cc/full/host1.png",
                                        "resolution": "1920x1080",
                                        "thumbs": { "small": "https://th.wallhaven.cc/small/host1.jpg" }
                                    }
                                ],
                                "meta": { "last_page": 1 }
                            })
                            .to_string()
                            .into_bytes(),
                        )
                    } else {
                        ("image/png", BLUE_PNG.to_vec())
                    };
                    let head = format!(
                        "HTTP/1.1 200 OK\r\ncontent-type: {ct}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
                        body.len()
                    );
                    let _ = socket.write_all(head.as_bytes()).await;
                    let _ = socket.write_all(&body).await;
                });
            }
        });
        Self {
            url: format!("http://{addr}/relay"),
            targets,
            task,
        }
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn wallpaper_rpc_media_search_and_desktop_follow_work_through_host() {
    let dialog = NativeDialog::default();
    let runner = dialog.runner();
    let relay = Relay::start().await;
    let relay_url = relay.url.clone();
    let desktop = FakeDesktop::new(None);
    let desktop_for_host = desktop.clone();
    let fixture = common::start_custom(
        |dir| {
            let legacy = json!({
                "state": {
                    "wallhavenApiKey": "host-migrated-key",
                    "backgroundOpacity": 0.4,
                    "backgroundBlur": 8
                },
                "version": 27
            });
            std::fs::write(dir.join("sc-settings.json"), legacy.to_string()).unwrap();
        },
        move |setup| {
            setup.dialogs = DialogsConfig::with_runner(runner);
            setup.images_upstream = relay_url;
            setup.wallpaper = WallpaperConfig::custom(Box::new(desktop_for_host))
                .with_poll_interval(Duration::from_millis(50));
        },
    )
    .await;

    let cookie = fixture.login().await;
    let mut socket = fixture.socket(&cookie).await;
    let snapshot = subscribe(&mut socket, &[STATE_KEY, LIST_KEY, SEARCH_FAMILY]).await;
    let initial = slice(&snapshot, STATE_KEY);
    assert_eq!(initial["name"], json!(null));
    assert_eq!(initial["opacity"], json!(0.4));
    assert_eq!(initial["blur"], json!(8));
    assert_eq!(initial["wallhaven_key_set"], json!(true));
    assert_eq!(slice(&snapshot, LIST_KEY), &json!([]));

    let picked = fixture.dir.path().join("picked.png");
    std::fs::write(&picked, RED_PNG).unwrap();
    *dialog.answer.lock().unwrap() = vec![picked];

    let added = fixture
        .rpc(
            &cookie,
            "wallpaper.pick",
            json!({ "dialog": { "label": "Images" } }),
        )
        .await;
    let name = added["name"].as_str().unwrap().to_owned();
    let url = added["url"].as_str().unwrap().to_owned();
    assert!(url.starts_with(&format!("/m/{MEDIA_ROUTE}/")));
    assert_eq!(dialog.seen.lock().unwrap()[0].mode, DialogMode::File);

    let media = fixture
        .client
        .get(format!("{}{url}", fixture.base))
        .header("cookie", &cookie)
        .send()
        .await
        .unwrap();
    assert_eq!(media.status(), StatusCode::OK);
    assert_eq!(media.headers()["content-type"], "image/png");
    assert_eq!(media.bytes().await.unwrap().as_ref(), RED_PNG);

    let state_push = next_slice(&mut socket, STATE_KEY).await;
    assert_eq!(state_push["name"], json!(name));
    assert_eq!(state_push["url"], json!(url));

    let search = fixture
        .rpc(
            &cookie,
            "wallpaper.search",
            json!({ "source": "wallhaven", "query": "city", "adult": true }),
        )
        .await;
    assert_eq!(search["status"], json!("ready"));
    assert_eq!(search["adult_active"], json!(true));
    assert_eq!(search["items"][0]["id"], json!("host1"));
    let search_key = WallpaperSearchQuery {
        source: WallpaperSource::Wallhaven,
        query: "city".to_owned(),
        category: None,
        color: None,
        adult: true,
    }
    .key();
    let family_key = format!("{SEARCH_FAMILY}{search_key}");
    assert!(fixture.host.app().store().get(&family_key).is_some());
    assert!(
        relay
            .targets
            .lock()
            .unwrap()
            .iter()
            .any(|t| t.contains("apikey=host-migrated-key") && t.contains("purity=111"))
    );

    let downloaded = fixture
        .rpc(
            &cookie,
            "wallpaper.download",
            json!({ "url": search["items"][0]["full"] }),
        )
        .await;
    let dl_name = downloaded["name"].as_str().unwrap().to_owned();
    let dl_url = downloaded["url"].as_str().unwrap().to_owned();
    let dl_media = fixture
        .client
        .get(format!("{}{dl_url}", fixture.base))
        .header("cookie", &cookie)
        .send()
        .await
        .unwrap();
    assert_eq!(dl_media.status(), StatusCode::OK);
    assert_eq!(dl_media.bytes().await.unwrap().as_ref(), BLUE_PNG);

    fixture
        .rpc(&cookie, "wallpaper.delete", json!({ "name": dl_name }))
        .await;
    let gone = fixture
        .client
        .get(format!("{}{dl_url}", fixture.base))
        .header("cookie", &cookie)
        .send()
        .await
        .unwrap();
    assert_eq!(gone.status(), StatusCode::NOT_FOUND);

    let os_wall = fixture.dir.path().join("desktop.png");
    std::fs::write(&os_wall, RED_PNG).unwrap();
    desktop.set(Some(os_wall));
    let followed = fixture
        .rpc(
            &cookie,
            "wallpaper.follow_desktop",
            json!({ "enabled": true }),
        )
        .await;
    assert_eq!(followed["following_desktop"], json!(true));
    assert_eq!(followed["desktop_lost"], json!(false));

    fixture.host.set_window(WindowState {
        visible: true,
        focused: true,
        fullscreen: false,
    });
    desktop.set(None);
    eventually("desktop lost flag set", || {
        let wallpaper = fixture.host.wallpaper().clone();
        async move { wallpaper.state().desktop_lost }
    })
    .await;
}
