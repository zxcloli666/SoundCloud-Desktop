#![allow(dead_code)]

use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use futures_util::{SinkExt, StreamExt, stream};
use reqwest::{Client, Response, StatusCode};
use sc_app::{
    App, Builder, Chunks, Config, Event, Family, NoPicker, Opener, PortError, Ports, Request,
    Scope, Slice, Stream, Window,
};
use sc_rpc::{Raw, RpcError};
use scd_http::{Server, Ui};
use serde_json::{Value, json};
use tokio::net::TcpStream;
use tokio::runtime::Handle;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream};

struct FakeWindow;

impl Window for FakeWindow {
    fn minimize(&self) -> Result<(), PortError> {
        Ok(())
    }

    fn toggle_maximize(&self) -> Result<(), PortError> {
        Ok(())
    }

    fn close(&self) -> Result<(), PortError> {
        Err(PortError::new("window is gone"))
    }

    fn start_drag(&self) -> Result<(), PortError> {
        Ok(())
    }

    fn set_fullscreen(&self, _: bool) -> Result<(), PortError> {
        Ok(())
    }

    fn is_fullscreen(&self) -> Result<bool, PortError> {
        Ok(true)
    }
}

struct FakeOpener;

impl Opener for FakeOpener {
    fn open_url(&self, _: &str) -> Result<(), PortError> {
        Ok(())
    }

    fn reveal_path(&self, _: &Path) -> Result<(), PortError> {
        Ok(())
    }
}

pub const UPLOAD_LIMIT: usize = 48 * 1024 * 1024;

pub struct Fixture {
    pub server: Server,
    pub files: tempfile::TempDir,
    pub counter: Slice<u64>,
    pub ping: Event<String>,
    pub open: Slice<u64>,
    pub news: Event<String>,
    pub items: Family<u64>,
    pub hot: Stream,
    pub warm: Stream,
    pub private: Stream,
    pub client: Client,
    pub base: String,
}

struct Parts {
    counter: Slice<u64>,
    ping: Event<String>,
    open: Slice<u64>,
    news: Event<String>,
    items: Family<u64>,
    hot: Stream,
    warm: Stream,
    private: Stream,
}

async fn upload(_: App, raw: Raw) -> Result<Value, RpcError> {
    let headers: Vec<&str> = raw.headers.iter().map(|(key, _)| key.as_str()).collect();
    Ok(json!({
        "len": raw.body.len(),
        "name": raw.header("x-test-name"),
        "headers": headers,
    }))
}

async fn look(_: App, _: ()) -> Result<String, RpcError> {
    Ok("shared".into())
}

fn module(builder: &mut Builder, dir: PathBuf) -> Parts {
    let parts = Parts {
        counter: builder.slice("test.counter", 0u64),
        ping: builder.event::<String>("test.ping"),
        open: builder.slice("test.open", 0u64),
        news: builder.event::<String>("test.news"),
        items: builder.family::<u64>("item:"),
        hot: builder.stream("test.hot"),
        warm: builder.stream("test.warm"),
        private: builder.stream("test.private"),
    };
    builder
        .route("test", move |_, request| serve(dir.clone(), request))
        .route("open", |_, _| async {
            sc_app::Response::bytes("text/plain", "shared")
        })
        .method("test.look", look)
        .method_bytes("test.upload", UPLOAD_LIMIT, &["x-test-name"], upload)
        .share("test.open")
        .share("test.news")
        .share("test.hot")
        .share("test.warm")
        .share("item:")
        .share("test.look")
        .share("open");
    parts
}

pub type Socket = WebSocketStream<MaybeTlsStream<TcpStream>>;

async fn serve(dir: PathBuf, request: Request) -> sc_app::Response {
    match request.path.as_str() {
        "bytes" => {
            sc_app::Response::bytes("text/plain", "hello").header("cache-control", "no-store")
        }
        "stream" => sc_app::Response::stream("application/octet-stream", slow_chunks()),
        "page" => sc_app::Response::bytes("text/html", "<script>parent.x = 1</script>"),
        path if path.starts_with("echo/") => {
            let seen = format!(
                "{}|{}|{}",
                request.path,
                request.query,
                request.header("cookie").is_some()
            );
            sc_app::Response::bytes("text/plain", seen)
        }
        name => sc_app::Response::file(&dir.join(name), "video/mp4", request.header("range")).await,
    }
}

fn slow_chunks() -> Chunks {
    Box::pin(stream::unfold(0u8, |at| async move {
        if at == 5 {
            return None;
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
        let chunk = Ok::<_, io::Error>(vec![at; 10].into());
        Some((chunk, at + 1))
    }))
}

pub async fn fixture() -> Fixture {
    fixture_with(Ui::Embedded).await
}

pub async fn fixture_with(ui: Ui) -> Fixture {
    let config = Config {
        version: "1.2.3".into(),
        data_dir: "data".into(),
        cache_dir: "cache".into(),
    };
    let ports = Ports {
        window: Arc::new(FakeWindow),
        opener: Arc::new(FakeOpener),
        picker: Arc::new(NoPicker),
    };
    let files = tempfile::tempdir().unwrap();
    std::fs::write(files.path().join("clip.mp4"), (0..100).collect::<Vec<u8>>()).unwrap();
    let dir = files.path().to_owned();
    let mut parts = None;
    let app = App::builder(config, Handle::current(), ports)
        .module(|builder| parts = Some(module(builder, dir)))
        .build();
    let parts = parts.unwrap();
    let server = Server::start(app, ui).await.unwrap();
    Fixture {
        base: format!("http://127.0.0.1:{}", server.port()),
        server,
        files,
        counter: parts.counter,
        ping: parts.ping,
        open: parts.open,
        news: parts.news,
        items: parts.items,
        hot: parts.hot,
        warm: parts.warm,
        private: parts.private,
        client: Client::new(),
    }
}

impl Fixture {
    pub fn port(&self) -> u16 {
        self.server.port()
    }

    pub fn issue_token(&self) -> String {
        let url = self.server.issue_url();
        let (base, token) = url.split_once("/#t=").expect("issued url carries a token");
        assert_eq!(base, self.base);
        token.to_owned()
    }

    pub async fn login(&self) -> String {
        let token = self.issue_token();
        self.cookie_for(&token).await
    }

    pub async fn login_scoped(&self) -> String {
        let token = self.server.issue_token(Scope::Shared);
        self.cookie_for(&token).await
    }

    async fn cookie_for(&self, token: &str) -> String {
        let response = self.login_with(token).await;
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
        let cookie = response.headers()["set-cookie"].to_str().unwrap();
        cookie.split(';').next().unwrap().to_owned()
    }

    pub async fn login_with(&self, token: &str) -> Response {
        self.client
            .post(format!("{}/auth", self.base))
            .json(&json!({ "token": token }))
            .send()
            .await
            .unwrap()
    }

    pub async fn rpc(&self, cookie: &str, method: &str, args: Value) -> Response {
        self.client
            .post(format!("{}/rpc/{method}", self.base))
            .header("cookie", cookie)
            .json(&args)
            .send()
            .await
            .unwrap()
    }

    pub async fn bytes(
        &self,
        cookie: &str,
        method: &str,
        body: impl Into<reqwest::Body>,
        headers: &[(&str, &str)],
    ) -> Response {
        let mut request = self
            .client
            .post(format!("{}/rpc/{method}", self.base))
            .header("cookie", cookie)
            .header("content-type", "application/octet-stream")
            .body(body);
        for (name, value) in headers {
            request = request.header(*name, *value);
        }
        request.send().await.unwrap()
    }

    pub async fn media(&self, cookie: &str, path: &str, range: Option<&str>) -> Response {
        let mut request = self
            .client
            .get(format!("{}/m/{path}", self.base))
            .header("cookie", cookie);
        if let Some(range) = range {
            request = request.header("range", range);
        }
        request.send().await.unwrap()
    }

    pub async fn socket(&self, cookie: &str) -> Socket {
        self.try_socket(cookie, None).await.unwrap()
    }

    pub async fn try_socket(
        &self,
        cookie: &str,
        origin: Option<&str>,
    ) -> Result<Socket, tokio_tungstenite::tungstenite::Error> {
        let mut request = format!("ws://127.0.0.1:{}/ws", self.port())
            .into_client_request()
            .unwrap();
        if !cookie.is_empty() {
            request
                .headers_mut()
                .insert("cookie", cookie.parse().unwrap());
        }
        if let Some(origin) = origin {
            request
                .headers_mut()
                .insert("origin", origin.parse().unwrap());
        }
        tokio_tungstenite::connect_async(request)
            .await
            .map(|(socket, _)| socket)
    }
}

pub async fn send(socket: &mut Socket, message: Value) {
    socket
        .send(Message::text(message.to_string()))
        .await
        .unwrap();
}

pub async fn next(socket: &mut Socket) -> Value {
    let message = tokio::time::timeout(std::time::Duration::from_secs(5), socket.next())
        .await
        .expect("no push message in time")
        .unwrap()
        .unwrap();
    serde_json::from_str(message.to_text().unwrap()).unwrap()
}

pub fn status(error: &tokio_tungstenite::tungstenite::Error) -> StatusCode {
    match error {
        tokio_tungstenite::tungstenite::Error::Http(response) => response.status(),
        other => panic!("not an http refusal: {other}"),
    }
}
