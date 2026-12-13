use crate::common;

use axum::Router;
use axum::extract::ws::{Message, WebSocketUpgrade};
use axum::http::HeaderMap;
use axum::response::{Html, Response};
use axum::routing::get;
use futures_util::{SinkExt, StreamExt};
use reqwest::StatusCode;
use scd_http::Ui;
use tokio::net::TcpListener;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;

async fn fake_vite() -> String {
    let router = Router::new()
        .route("/", get(|| async { Html("<html>vite</html>") }))
        .route("/src/main.tsx", get(|| async { "console.log(1)" }))
        .route(
            "/host",
            get(|headers: HeaderMap| async move { headers["host"].to_str().unwrap().to_owned() }),
        )
        .route(
            "/hmr",
            get(|socket: WebSocketUpgrade| async move {
                socket
                    .protocols(["vite-hmr"])
                    .on_upgrade(|mut socket| async move {
                        while let Some(Ok(Message::Text(text))) = socket.recv().await {
                            let _ = socket
                                .send(Message::Text(format!("echo {text}").into()))
                                .await;
                        }
                    }) as Response
            }),
        );
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, router).await });
    url
}

#[tokio::test]
async fn pages_come_from_the_dev_server_with_the_csp() {
    let vite = fake_vite().await;
    let fixture = common::fixture_with(Ui::dev(&vite).unwrap()).await;
    let page = fixture
        .client
        .get(format!("{}/", fixture.base))
        .send()
        .await
        .unwrap();
    assert_eq!(page.status(), StatusCode::OK);
    let csp = page.headers()["content-security-policy"]
        .to_str()
        .unwrap()
        .to_owned();
    let port = fixture.port();
    assert!(csp.contains("default-src 'self'"), "{csp}");
    assert!(
        csp.contains(&format!(
            "connect-src 'self' ws://127.0.0.1:{port} ws://localhost:{port}"
        )),
        "{csp}"
    );
    assert!(csp.contains("img-src 'self' data: blob:"), "{csp}");
    assert!(csp.contains("media-src 'self' blob:"), "{csp}");
    assert_eq!(page.text().await.unwrap(), "<html>vite</html>");

    let script = fixture
        .client
        .get(format!("{}/src/main.tsx", fixture.base))
        .send()
        .await
        .unwrap();
    assert_eq!(script.text().await.unwrap(), "console.log(1)");
}

#[tokio::test]
async fn the_dev_server_sees_its_own_host() {
    let vite = fake_vite().await;
    let fixture = common::fixture_with(Ui::dev(&vite).unwrap()).await;
    let host = fixture
        .client
        .get(format!("{}/host", fixture.base))
        .send()
        .await
        .unwrap();
    assert_eq!(
        host.text().await.unwrap(),
        vite.trim_start_matches("http://")
    );
}

#[tokio::test]
async fn the_api_stays_ours_and_guarded_in_dev() {
    let vite = fake_vite().await;
    let fixture = common::fixture_with(Ui::dev(&vite).unwrap()).await;
    let rpc = fixture
        .client
        .post(format!("{}/rpc/app.info", fixture.base))
        .send()
        .await
        .unwrap();
    assert_eq!(rpc.status(), StatusCode::UNAUTHORIZED);
    let page = fixture
        .client
        .get(format!("{}/", fixture.base))
        .header("host", "evil.example")
        .send()
        .await
        .unwrap();
    assert_eq!(page.status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn the_hmr_socket_is_piped_through() {
    let vite = fake_vite().await;
    let fixture = common::fixture_with(Ui::dev(&vite).unwrap()).await;
    let mut request = format!("ws://127.0.0.1:{}/hmr", fixture.port())
        .into_client_request()
        .unwrap();
    request
        .headers_mut()
        .insert("sec-websocket-protocol", "vite-hmr".parse().unwrap());
    let (mut socket, response) = tokio_tungstenite::connect_async(request).await.unwrap();
    assert_eq!(response.headers()["sec-websocket-protocol"], "vite-hmr");
    socket
        .send(tokio_tungstenite::tungstenite::Message::text("hi"))
        .await
        .unwrap();
    let answer = socket.next().await.unwrap().unwrap();
    assert_eq!(answer.to_text().unwrap(), "echo hi");
}

#[tokio::test]
async fn a_dead_dev_server_is_a_bad_gateway() {
    let fixture = common::fixture_with(Ui::dev("http://127.0.0.1:1").unwrap()).await;
    let page = fixture
        .client
        .get(format!("{}/", fixture.base))
        .send()
        .await
        .unwrap();
    assert_eq!(page.status(), StatusCode::BAD_GATEWAY);
}

#[test]
fn dev_urls_must_be_plain_http() {
    for bad in ["", "vite", "https://127.0.0.1:1420", "ftp://x", "/path"] {
        assert!(Ui::dev(bad).is_err(), "{bad}");
    }
    assert!(Ui::dev("http://127.0.0.1:1420").is_ok());
}
