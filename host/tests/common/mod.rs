#![allow(dead_code)]

pub mod media_files;

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use reqwest::{Client, StatusCode};
use sc_api::testing::{Hit, Reply, Server, endpoints};
use sc_app::{PortError, Window};
use scd_host::{Host, Setup};
use scd_opener::OpenAction;
use serde_json::{Value, json};
use tempfile::TempDir;
use tokio::net::TcpStream;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream};

pub const FAKE_TOKEN: &str = "fake-session-for-tests";
pub const USER: &str = r#"{"id":7,"urn":"soundcloud:users:7","username":"fixture"}"#;

pub const LYRICS: &str =
    r#"{"syncedLrc":"[00:00.00]la la la","plainText":null,"source":"lrclib","status":"found"}"#;

pub type Socket = WebSocketStream<MaybeTlsStream<TcpStream>>;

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

struct OwnedRuntime(Option<tokio::runtime::Runtime>);

impl Drop for OwnedRuntime {
    fn drop(&mut self) {
        if let Some(runtime) = self.0.take() {
            let _ = std::thread::spawn(move || drop(runtime)).join();
        }
    }
}

pub struct Fixture {
    pub host: Host,
    pub api: Server,
    pub base: String,
    pub client: Client,
    pub opened: Arc<Mutex<Vec<OpenAction>>>,
    _runtime: OwnedRuntime,
    pub dir: TempDir,
}

pub async fn start() -> Fixture {
    start_with(|_| {}).await
}

pub async fn start_with(fill: impl FnOnce(&Path)) -> Fixture {
    start_custom(fill, |_| {}).await
}

pub async fn start_custom(fill: impl FnOnce(&Path), tweak: impl FnOnce(&mut Setup)) -> Fixture {
    let dir = tempfile::tempdir().unwrap();
    fill(dir.path());
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(4)
        .enable_all()
        .build()
        .unwrap();
    let (api, status) = runtime
        .spawn(async { (Server::start(answer).await, Server::closed().await) })
        .await
        .unwrap();
    let opened = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&opened);
    let mut setup = Setup::in_dir(dir.path());
    setup.opener = setup.opener.with_runner(Arc::new(move |action| {
        sink.lock().unwrap().push(action);
        Ok(())
    }));
    setup.api = endpoints(&api.base, &api.base, &status);
    setup.bases = bases(&api.base);
    setup.images_upstream = status.clone();
    setup.news.raw_base = status.clone();
    setup.pay.base = status.clone();
    setup.silent = true;
    setup.scrobble = sc_scrobble::Endpoints {
        lastfm_api: status.clone(),
        lastfm_auth_page: status.clone(),
        listenbrainz_api: status.clone(),
        listenbrainz_site: status,
    };
    tweak(&mut setup);
    let host = runtime
        .spawn(async move { Host::start(setup, Arc::new(NoWindow), None).await.unwrap() })
        .await
        .unwrap();
    let url = host.issue_url();
    let base = url.split_once("/#t=").unwrap().0.to_owned();
    Fixture {
        host,
        api,
        base,
        client: Client::new(),
        opened,
        _runtime: OwnedRuntime(Some(runtime)),
        dir,
    }
}

pub fn answer(hit: &Hit) -> Reply {
    match hit.path.split('?').next() {
        Some("/me") => Reply::json(200, USER),
        Some("/me/subscription") => Reply::json(200, r#"{"premium":false}"#),
        Some(path) if path.starts_with("/tracks/") && path.ends_with("/stream") => {
            Reply::json(307, "").header("location", "/audio/1")
        }
        Some("/audio/1") => Reply::json(200, &wav()).header("x-audio-quality", "hq"),
        Some(path) if path.starts_with("/lyrics/") && !path.ends_with("/own") => {
            Reply::json(200, LYRICS)
        }
        _ => Reply::json(200, "{}"),
    }
}

pub fn bases(base: &str) -> sc_cache::Bases {
    sc_cache::Bases {
        api: base.to_owned(),
        api_star: base.to_owned(),
        stream: base.to_owned(),
        stream_star: base.to_owned(),
        storage: base.to_owned(),
        storage_star: base.to_owned(),
    }
}

fn wav() -> String {
    let samples: u32 = 98_048;
    let mut bytes = b"RIFF".to_vec();
    bytes.extend((36 + samples).to_le_bytes());
    bytes.extend(b"WAVEfmt ");
    bytes.extend(16u32.to_le_bytes());
    bytes.extend(1u16.to_le_bytes());
    bytes.extend(1u16.to_le_bytes());
    bytes.extend(8000u32.to_le_bytes());
    bytes.extend(8000u32.to_le_bytes());
    bytes.extend(1u16.to_le_bytes());
    bytes.extend(8u16.to_le_bytes());
    bytes.extend(b"data");
    bytes.extend(samples.to_le_bytes());
    bytes.resize(bytes.len() + samples as usize, b'@');
    String::from_utf8(bytes).expect("an 8-bit wav of plain ascii bytes")
}

pub fn picking(answer: Vec<PathBuf>) -> scd_dialogs::DialogRunner {
    Arc::new(move |_| {
        let answer = answer.clone();
        Box::pin(async move { Ok(answer) })
    })
}

pub fn legacy_files(dir: &Path) {
    let settings = json!({
        "state": {
            "language": "ru",
            "crossfadeSec": 4,
            "accentColor": "#112233",
            "uiScale": 110
        },
        "version": 27
    });
    let auth = json!({ "state": { "sessionId": FAKE_TOKEN }, "version": 0 });
    let scrobble = json!({
        "lastfm": null,
        "listenbrainz": { "token": "fake-listenbrainz-token", "profile": { "name": "fixture" } }
    });
    std::fs::write(dir.join("sc-settings.json"), settings.to_string()).unwrap();
    std::fs::write(dir.join("sc-auth.json"), auth.to_string()).unwrap();
    std::fs::write(dir.join("scrobble_accounts.json"), scrobble.to_string()).unwrap();
}

impl Fixture {
    pub async fn login(&self) -> String {
        let url = self.host.issue_url();
        let token = url.split_once("/#t=").unwrap().1;
        let login = self
            .client
            .post(format!("{}/auth", self.base))
            .json(&json!({ "token": token }))
            .send()
            .await
            .unwrap();
        assert_eq!(login.status(), StatusCode::NO_CONTENT);
        let cookie = login.headers()["set-cookie"].to_str().unwrap();
        cookie.split(';').next().unwrap().to_owned()
    }

    pub async fn rpc(&self, cookie: &str, method: &str, args: Value) -> Value {
        let response = self
            .client
            .post(format!("{}/rpc/{method}", self.base))
            .header("cookie", cookie)
            .json(&args)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK, "{method}");
        response.json().await.unwrap()
    }

    pub async fn socket(&self, cookie: &str) -> Socket {
        let url = self.base.replacen("http://", "ws://", 1);
        let mut request = format!("{url}/ws").into_client_request().unwrap();
        request
            .headers_mut()
            .insert("cookie", cookie.parse().unwrap());
        tokio_tungstenite::connect_async(request).await.unwrap().0
    }
}

pub async fn subscribe(socket: &mut Socket, keys: &[&str]) -> Value {
    let message = json!({ "type": "subscribe", "keys": keys });
    socket
        .send(Message::text(message.to_string()))
        .await
        .unwrap();
    let snapshot = next(socket).await;
    assert_eq!(snapshot["type"], "snapshot");
    snapshot
}

pub async fn next(socket: &mut Socket) -> Value {
    tokio::time::timeout(Duration::from_secs(30), async {
        loop {
            if let Message::Text(text) = socket.next().await.unwrap().unwrap() {
                return serde_json::from_str(text.as_str()).unwrap();
            }
        }
    })
    .await
    .expect("no push message in time")
}

pub fn slice<'a>(snapshot: &'a Value, key: &str) -> &'a Value {
    snapshot["slices"]
        .as_array()
        .unwrap()
        .iter()
        .find(|slice| slice["key"] == key)
        .map(|slice| &slice["value"])
        .unwrap_or_else(|| panic!("no {key} in {snapshot}"))
}

pub async fn next_slice(socket: &mut Socket, key: &str) -> Value {
    loop {
        let message = next(socket).await;
        if message["type"] == "slice" && message["key"] == key {
            return message["value"].clone();
        }
    }
}

pub async fn eventually(what: &str, mut check: impl AsyncFnMut() -> bool) {
    for _ in 0..1500 {
        if check().await {
            return;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    panic!("{what} never happened");
}
