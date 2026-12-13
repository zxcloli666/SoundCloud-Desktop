#![allow(dead_code)]

pub mod app;

use std::sync::Arc;

use futures_util::{SinkExt, StreamExt};
use reqwest::{Client, Response, StatusCode};
use sc_app::{App, Config, Event, Family, NoPicker, Ports, Scope, Slice, Stream};
use scd_http::{Server, Ui};
use serde_json::{Value, json};
use tokio::net::TcpStream;
use tokio::runtime::Handle;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream};

use self::app::{FakeOpener, FakeWindow, module};

pub type Socket = WebSocketStream<MaybeTlsStream<TcpStream>>;

pub struct Fixture {
    pub app: App,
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
    let server = Server::start(app.clone(), ui).await.unwrap();
    Fixture {
        app,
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
