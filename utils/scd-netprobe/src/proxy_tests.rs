use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use hyper_util::client::proxy::matcher::Matcher;
use sc_net::{ProxyLayer, wreq};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

use super::{OsSystemProxy, REREAD};
use crate::registry::registry_matcher;
use crate::snapshot::{Registry, Snapshot};

async fn serve(reply: &'static str) -> SocketAddr {
    reply_server(reply, None).await
}

async fn serve_redirect(reply: &'static str, location: String) -> SocketAddr {
    reply_server(reply, Some(location)).await
}

async fn reply_server(reply: &'static str, location: Option<String>) -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        while let Ok((mut socket, _)) = listener.accept().await {
            let location = location.clone();
            tokio::spawn(async move {
                let mut raw = Vec::new();
                let mut buf = [0u8; 1024];
                while !raw.windows(4).any(|part| part == b"\r\n\r\n") {
                    let read = socket.read(&mut buf).await.unwrap_or(0);
                    if read == 0 {
                        break;
                    }
                    raw.extend_from_slice(&buf[..read]);
                }
                let first_line = raw.split(|byte| *byte == b'\r').next().unwrap_or_default();
                let starts = first_line.windows(6).any(|part| part == b"/start");
                let answer = match location {
                    Some(location) if starts => format!(
                        "HTTP/1.1 302 Found\r\nlocation: {location}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{reply}",
                        reply.len()
                    ),
                    _ => format!(
                        "HTTP/1.1 200 OK\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{reply}",
                        reply.len()
                    ),
                };
                let _ = socket.write_all(answer.as_bytes()).await;
            });
        }
    });
    addr
}

fn client(proxy: OsSystemProxy) -> wreq::Client {
    wreq::Client::builder()
        .no_proxy()
        .redirect(wreq::redirect::Policy::limited(5))
        .layer(ProxyLayer::new(Arc::new(proxy)))
        .build()
        .unwrap()
}

fn registry_client(server: String, overrides: &'static str) -> wreq::Client {
    client(OsSystemProxy::with_reader(
        move || {
            let registry = Registry {
                server: server.clone(),
                overrides: overrides.to_string(),
            };
            Snapshot::new(registry_matcher(&server, overrides), Some(registry))
        },
        REREAD,
    ))
}

async fn body_of(client: &wreq::Client, url: &str) -> String {
    client.get(url).send().await.unwrap().text().await.unwrap()
}

#[tokio::test]
async fn a_request_goes_through_the_proxy_the_system_names() {
    let addr = serve("via proxy").await;
    let proxy = OsSystemProxy::with_reader(
        move || {
            let matcher = Matcher::builder().http(format!("http://{addr}")).build();
            Snapshot::new(matcher, None)
        },
        REREAD,
    );
    let client = client(proxy);

    let body = body_of(&client, "http://api.scnative.dev/health").await;

    assert_eq!(body, "via proxy");
}

#[tokio::test]
async fn a_proxy_switched_on_later_carries_the_next_request() {
    let target = format!("http://{}/health", serve("direct").await);
    let proxy = format!("http://{}", serve("via proxy").await);
    let on = Arc::new(AtomicBool::new(false));
    let switch = on.clone();
    let client = client(OsSystemProxy::with_reader(
        move || {
            let mut builder = Matcher::builder();
            if switch.load(Ordering::SeqCst) {
                builder = builder.http(proxy.clone());
            }
            Snapshot::new(builder.build(), None)
        },
        Duration::ZERO,
    ));

    assert_eq!(body_of(&client, &target).await, "direct");
    on.store(true, Ordering::SeqCst);
    assert_eq!(body_of(&client, &target).await, "via proxy");
    on.store(false, Ordering::SeqCst);
    assert_eq!(body_of(&client, &target).await, "direct");
}

#[tokio::test]
async fn a_bypassed_host_redirecting_to_a_proxied_one_takes_the_proxy_on_that_hop() {
    let proxy = serve("via proxy").await;
    let first = serve_redirect("bypassed", "http://api.scnative.dev/health".into()).await;
    let client = registry_client(proxy.to_string(), "localhost");

    let body = body_of(&client, &format!("http://localhost:{}/start", first.port())).await;

    assert_eq!(body, "via proxy");
}

#[tokio::test]
async fn a_proxied_host_redirecting_to_a_bypassed_one_goes_direct_on_that_hop() {
    let direct = serve("direct").await;
    let proxy = serve_redirect(
        "via proxy",
        format!("http://localhost:{}/health", direct.port()),
    )
    .await;
    let client = registry_client(proxy.to_string(), "localhost");

    let body = body_of(&client, "http://api.scnative.dev/start").await;

    assert_eq!(body, "direct");
}

#[tokio::test]
async fn stale_refresh_runs_in_background_without_blocking_callers() {
    use std::sync::atomic::AtomicUsize;
    use std::time::Instant;

    use sc_net::SystemProxy;

    let calls = Arc::new(AtomicUsize::new(0));
    let calls_bg = Arc::clone(&calls);
    let proxy = OsSystemProxy::with_reader(
        move || {
            let n = calls_bg.fetch_add(1, Ordering::SeqCst);
            let mut builder = Matcher::builder();
            if n > 0 {
                std::thread::sleep(Duration::from_millis(120));
                builder = builder.http("http://127.0.0.1:8080");
            }
            Snapshot::new(builder.build(), None)
        },
        Duration::from_millis(20),
    );

    tokio::time::sleep(Duration::from_millis(30)).await;

    let start = Instant::now();
    assert!(!proxy.is_proxied("http://api.scnative.dev/health"));
    assert!(!proxy.is_proxied("http://api.scnative.dev/health"));
    assert!(
        start.elapsed() < Duration::from_millis(80),
        "stale proxy refresh blocked caller for {:?}",
        start.elapsed()
    );

    tokio::time::sleep(Duration::from_millis(200)).await;
    assert_eq!(calls.load(Ordering::SeqCst), 2);
    assert!(proxy.is_proxied("http://api.scnative.dev/health"));
}

#[tokio::test]
async fn a_per_protocol_setting_proxies_the_scheme_of_the_first_hop() {
    let http = serve("via http proxy").await;
    let client = registry_client(format!("http={http};https=127.0.0.1:9"), "");

    let body = body_of(&client, "http://api.scnative.dev/health").await;

    assert_eq!(body, "via http proxy");
}
