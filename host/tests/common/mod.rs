#![allow(dead_code)]

mod fixtures;
pub mod media_files;

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use reqwest::{Client, StatusCode};
use sc_api::testing::{Server, endpoints};
use sc_app::{PortError, Window};
use scd_host::{Host, Setup};
use scd_opener::OpenAction;
use serde_json::{Value, json};
use tempfile::TempDir;
use tokio::net::TcpStream;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream};

#[allow(unused_imports)]
pub use fixtures::{FAKE_TOKEN, LYRICS, USER, answer, bases, legacy_files, picking};

const SHUTDOWN_TIMEOUT: Duration = Duration::from_secs(10);
const HTTP_TIMEOUT: Duration = Duration::from_secs(30);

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
        let Some(runtime) = self.0.take() else {
            return;
        };
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            drop(runtime);
            let _ = tx.send(());
        });
        if rx.recv_timeout(SHUTDOWN_TIMEOUT).is_err() && !std::thread::panicking() {
            panic!(
                "host test runtime did not shut down within {}s",
                SHUTDOWN_TIMEOUT.as_secs()
            );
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
        client: Client::builder().timeout(HTTP_TIMEOUT).build().unwrap(),
        opened,
        _runtime: OwnedRuntime(Some(runtime)),
        dir,
    }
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
        let status = response.status();
        let body = response.text().await.unwrap();
        assert_eq!(status, StatusCode::OK, "{method}: {body}");
        serde_json::from_str(&body).unwrap()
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

pub async fn wait_slice(
    fixture: &Fixture,
    what: &str,
    key: &str,
    mut pred: impl FnMut(&Value) -> bool,
) -> Value {
    let store = fixture.host.app().store().clone();
    let mut bus = store.bus().subscribe();
    tokio::time::timeout(Duration::from_secs(30), async {
        loop {
            if let Some(slice) = store.get(key)
                && pred(&slice.value)
            {
                return (*slice.value).clone();
            }
            match bus.recv().await {
                Ok(_) | Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => {}
                Err(tokio::sync::broadcast::error::RecvError::Closed) => {
                    panic!("store bus closed while waiting for {what}");
                }
            }
        }
    })
    .await
    .unwrap_or_else(|_| panic!("{what} never happened"))
}

pub async fn flush_host(fixture: &Fixture) {
    let rt = fixture.host.app().runtime().clone();
    for _ in 0..8 {
        rt.spawn(tokio::task::yield_now()).await.unwrap();
    }
}

pub async fn set_surface_and_settle(fixture: &Fixture, visible: bool) {
    fixture.host.set_surface("main", visible);
    let app = fixture.host.app().clone();
    let mut drawing = app.watch_drawing();
    tokio::time::timeout(Duration::from_secs(15), async {
        while *drawing.borrow_and_update() != visible {
            drawing.changed().await.unwrap();
        }
    })
    .await
    .unwrap_or_else(|_| panic!("drawing never became {visible}"));
    flush_host(fixture).await;
}
