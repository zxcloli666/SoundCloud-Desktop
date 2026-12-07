#![allow(dead_code)]

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};
use sc_app::testing::ScriptedPicker;
use sc_app::{App, Config, Opener, PortError, Ports, Window};
use sc_net::{Net, NetConfig};
use sc_store::Store;
use scd_keychain::KeychainConfig;
use scd_settings::DesktopSettingsHandle;
use scd_wallpaper::{
    DesktopReader, Reading, WALLPAPER_EXTENSIONS, WallpaperConfig, WallpaperHandle, WallpaperState,
};
use tempfile::TempDir;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::runtime::Handle;
use tokio::sync::Notify;
use tokio::task::JoinHandle;

pub const RED_PNG: &[u8] = &[
    137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0, 0, 1, 8, 6, 0,
    0, 0, 31, 21, 196, 137, 0, 0, 0, 13, 73, 68, 65, 84, 120, 156, 99, 248, 207, 192, 240, 31, 0,
    5, 0, 1, 255, 137, 153, 61, 29, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130,
];

pub const BLUE_PNG: &[u8] = &[
    137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0, 0, 1, 8, 6, 0,
    0, 0, 31, 21, 196, 137, 0, 0, 0, 13, 73, 68, 65, 84, 120, 156, 99, 96, 96, 248, 255, 31, 0, 3,
    4, 1, 255, 111, 22, 224, 58, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130,
];

struct NoWindow;

impl Window for NoWindow {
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

struct NoOpener;

impl Opener for NoOpener {
    fn open_url(&self, _: &str) -> Result<(), PortError> {
        Ok(())
    }

    fn reveal_path(&self, _: &Path) -> Result<(), PortError> {
        Ok(())
    }
}

#[derive(Clone, Default)]
pub struct FakeReader {
    current: Arc<Mutex<Option<PathBuf>>>,
    calls: Arc<AtomicUsize>,
    pub called: Arc<Notify>,
}

impl FakeReader {
    pub fn new(initial: Option<PathBuf>) -> Self {
        Self {
            current: Arc::new(Mutex::new(initial)),
            calls: Arc::new(AtomicUsize::new(0)),
            called: Arc::new(Notify::new()),
        }
    }

    pub fn set(&self, path: Option<PathBuf>) {
        *self.current.lock().unwrap() = path;
    }

    pub fn calls(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }
}

impl DesktopReader for FakeReader {
    fn current(&self) -> Reading {
        let path = self.current.lock().unwrap().clone();
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.called.notify_waiters();
        Box::pin(async move { path })
    }

    fn formats(&self) -> &'static [&'static str] {
        &WALLPAPER_EXTENSIONS
    }
}

#[derive(Clone, Debug)]
pub struct RecordedRequest {
    pub target_url: String,
    pub headers: HashMap<String, String>,
}

pub struct FakeRelay {
    pub url: String,
    requests: Arc<Mutex<Vec<RecordedRequest>>>,
    task: JoinHandle<()>,
}

impl Drop for FakeRelay {
    fn drop(&mut self) {
        self.task.abort();
    }
}

impl FakeRelay {
    pub async fn start<F>(handler: F) -> Self
    where
        F: Fn(&RecordedRequest) -> (u16, String, Vec<u8>) + Send + Sync + 'static,
    {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let requests = Arc::new(Mutex::new(Vec::new()));
        let recorded = Arc::clone(&requests);
        let handler = Arc::new(handler);
        let task = tokio::spawn(async move {
            while let Ok((mut socket, _)) = listener.accept().await {
                let recorded = Arc::clone(&recorded);
                let handler = Arc::clone(&handler);
                tokio::spawn(async move {
                    let mut raw = Vec::new();
                    let mut buf = [0u8; 4096];
                    while !raw.windows(4).any(|w| w == b"\r\n\r\n") {
                        let read = socket.read(&mut buf).await.unwrap_or(0);
                        if read == 0 {
                            break;
                        }
                        raw.extend_from_slice(&buf[..read]);
                    }
                    let text = String::from_utf8_lossy(&raw);
                    let mut headers = HashMap::new();
                    for line in text.lines().skip(1) {
                        if let Some((k, v)) = line.split_once(':') {
                            headers.insert(k.trim().to_ascii_lowercase(), v.trim().to_owned());
                        }
                    }
                    let target_url = headers
                        .get("x-target")
                        .and_then(|v| BASE64.decode(v.as_bytes()).ok())
                        .and_then(|b| String::from_utf8(b).ok())
                        .unwrap_or_default();
                    let req = RecordedRequest {
                        target_url,
                        headers,
                    };
                    recorded.lock().unwrap().push(req.clone());
                    let (status, ct, body) = handler(&req);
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
            url: format!("http://{addr}/relay"),
            requests,
            task,
        }
    }

    pub fn requests(&self) -> Vec<RecordedRequest> {
        self.requests.lock().unwrap().clone()
    }
}

pub struct Harness {
    pub app: App,
    pub wallpaper: WallpaperHandle,
    pub desktop: DesktopSettingsHandle,
    pub picker: ScriptedPicker,
    pub dir: TempDir,
}

impl Harness {
    pub fn new(config: WallpaperConfig) -> Self {
        Self::build(tempfile::tempdir().unwrap(), config, None, true)
    }
    pub fn with_dir(dir: TempDir, config: WallpaperConfig) -> Self {
        Self::build(dir, config, None, true)
    }
    pub fn with_dir_hidden(dir: TempDir, config: WallpaperConfig) -> Self {
        Self::build(dir, config, None, false)
    }
    pub fn with_upstream(config: WallpaperConfig, upstream: String) -> Self {
        Self::build(tempfile::tempdir().unwrap(), config, Some(upstream), true)
    }
    pub fn with_dir_and_upstream(dir: TempDir, config: WallpaperConfig, upstream: String) -> Self {
        Self::build(dir, config, Some(upstream), true)
    }
    fn build(
        dir: TempDir,
        config: WallpaperConfig,
        images_upstream: Option<String>,
        start_visible: bool,
    ) -> Self {
        let (data_dir, cache_dir) = (dir.path().join("data"), dir.path().join("cache"));
        fs::create_dir_all(&data_dir).unwrap();
        fs::create_dir_all(&cache_dir).unwrap();
        let picker = ScriptedPicker::default();
        let ports = Ports {
            window: Arc::new(NoWindow),
            opener: Arc::new(NoOpener),
            picker: Arc::new(picker.clone()),
        };
        let app_config = Config {
            version: "9.1.0-test".to_owned(),
            data_dir: data_dir.clone(),
            cache_dir: cache_dir.clone(),
        };
        let mut builder = App::builder(app_config, Handle::current(), ports);
        if !start_visible {
            builder.window().set(sc_app::WindowState {
                visible: false,
                focused: false,
                fullscreen: false,
            });
        }
        let store = Store::new(data_dir.join("state"), Handle::current());
        let chat = data_dir.join("chat");
        let kc_cfg = KeychainConfig::in_memory(chat.clone(), chat.join("chat.db"));
        let keychain = scd_keychain::register(&mut builder, kc_cfg);
        let desktop = scd_settings::register(&mut builder, &store, &keychain).unwrap();
        let mut net_config = NetConfig::new(&data_dir, &cache_dir);
        if let Some(upstream) = images_upstream {
            net_config.images_upstream = upstream;
        }
        let net = Net::new(net_config).unwrap();
        sc_net::register(&mut builder, &net);
        let wallpaper = scd_wallpaper::register(&mut builder, config, net, desktop.clone());
        let app = builder.build();
        Self {
            app,
            wallpaper,
            desktop,
            picker,
            dir,
        }
    }
}

impl Drop for Harness {
    fn drop(&mut self) {
        self.wallpaper.shutdown();
    }
}

pub async fn wait_state(app: &App, predicate: impl Fn(&WallpaperState) -> bool) -> WallpaperState {
    let handle = app.state::<WallpaperHandle>();
    let mut bus = app.store().bus().subscribe();
    let current = handle.state();
    if predicate(&current) {
        return current;
    }
    tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            match bus.recv().await {
                Ok(_) | Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => {
                    let next = handle.state();
                    if predicate(&next) {
                        return next;
                    }
                }
                Err(tokio::sync::broadcast::error::RecvError::Closed) => {
                    panic!("bus closed while waiting for wallpaper state");
                }
            }
        }
    })
    .await
    .expect("wallpaper state predicate did not match in time")
}
