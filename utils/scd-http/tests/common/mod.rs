#![allow(dead_code)]

use std::path::Path;
use std::sync::Arc;

use futures_util::{SinkExt, StreamExt};
use reqwest::{Client, Response, StatusCode};
use sc_app::{App, Config, Event, Opener, PortError, Ports, Slice, Window};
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

pub struct Fixture {
    pub server: Server,
    pub counter: Slice<u64>,
    pub ping: Event<String>,
    pub client: Client,
    pub base: String,
}

pub type Socket = WebSocketStream<MaybeTlsStream<TcpStream>>;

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
    };
    let mut slice = None;
    let mut event = None;
    let app = App::builder(config, Handle::current(), ports)
        .module(|builder| {
            slice = Some(builder.slice("test.counter", 0u64));
            event = Some(builder.event::<String>("test.ping"));
        })
        .build();
    let server = Server::start(app, ui).await.unwrap();
    Fixture {
        base: format!("http://127.0.0.1:{}", server.port()),
        server,
        counter: slice.unwrap(),
        ping: event.unwrap(),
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
        let response = self.login_with(&token).await;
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
