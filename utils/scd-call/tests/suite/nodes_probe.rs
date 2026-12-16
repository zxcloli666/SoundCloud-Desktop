use std::sync::Arc;
use std::time::Duration;

use sc_net::wreq::Client;
use scd_call::candidates;
use scd_call::nodes::{self, PROBE_BYTES, Reach};
use sha2::{Digest, Sha256};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::Barrier;
use tokio::task::AbortHandle;

struct TestServer {
    base: String,
    task: AbortHandle,
}

impl Drop for TestServer {
    fn drop(&mut self) {
        self.task.abort();
    }
}

async fn start_server<F, Fut>(handler: F) -> TestServer
where
    F: Fn(tokio::net::TcpStream) -> Fut + Send + Sync + 'static,
    Fut: std::future::Future<Output = ()> + Send + 'static,
{
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let handler = Arc::new(handler);
    let task = tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            let handler = Arc::clone(&handler);
            tokio::spawn(async move {
                handler(stream).await;
            });
        }
    })
    .abort_handle();
    TestServer {
        base: format!("http://{addr}"),
        task,
    }
}

async fn read_request(stream: &mut tokio::net::TcpStream) -> String {
    let mut raw = Vec::new();
    let mut buf = [0u8; 1024];
    while !raw.windows(4).any(|window| window == b"\r\n\r\n") {
        let read = stream.read(&mut buf).await.unwrap_or(0);
        if read == 0 {
            break;
        }
        raw.extend_from_slice(&buf[..read]);
    }
    String::from_utf8_lossy(&raw).into_owned()
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn plain_client() -> Client {
    Client::builder().no_proxy().build().unwrap()
}

#[tokio::test]
async fn inspect_clear_with_valid_digest_and_version() {
    let body = vec![0x5a_u8; PROBE_BYTES as usize];
    let digest = sha256_hex(&body).to_ascii_uppercase();
    let server = start_server(move |mut stream| {
        let body = body.clone();
        let digest = digest.clone();
        async move {
            let req = read_request(&mut stream).await;
            assert!(req.starts_with("GET /probe?bytes=65536 "), "{req}");
            let header = format!(
                "HTTP/1.1 200 OK\r\ncontent-length: {}\r\nx-probe-sha256: {digest}\r\nx-node-version:  3.7.12 \r\nconnection: close\r\n\r\n",
                body.len()
            );
            let _ = stream.write_all(header.as_bytes()).await;
            let _ = stream.write_all(&body).await;
        }
    })
    .await;

    let probe = nodes::inspect(&plain_client(), &server.base).await;
    assert_eq!(probe.reach, Reach::Clear);
    assert!(probe.usable());
    assert_eq!(probe.node_version.as_deref(), Some("3.7.12"));
}

#[tokio::test]
async fn inspect_clear_without_digest_ignores_overlong_and_blank_version() {
    let body = vec![0x33_u8; PROBE_BYTES as usize];
    let overlong = "v".repeat(33);
    let server_long = start_server({
        let body = body.clone();
        move |mut stream| {
            let body = body.clone();
            let overlong = overlong.clone();
            async move {
                let _ = read_request(&mut stream).await;
                let header = format!(
                    "HTTP/1.1 200 OK\r\ncontent-length: {}\r\nx-node-version: {overlong}\r\nconnection: close\r\n\r\n",
                    body.len()
                );
                let _ = stream.write_all(header.as_bytes()).await;
                let _ = stream.write_all(&body).await;
            }
        }
    })
    .await;
    let server_blank = start_server(move |mut stream| {
        let body = body.clone();
        async move {
            let _ = read_request(&mut stream).await;
            let header = format!(
                "HTTP/1.1 200 OK\r\ncontent-length: {}\r\nx-node-version:    \r\nconnection: close\r\n\r\n",
                body.len()
            );
            let _ = stream.write_all(header.as_bytes()).await;
            let _ = stream.write_all(&body).await;
        }
    })
    .await;

    let client = plain_client();
    let probe_long = nodes::inspect(&client, &server_long.base).await;
    assert_eq!(probe_long.reach, Reach::Clear);
    assert_eq!(probe_long.node_version, None);
    assert_eq!(probe_long.version_or_unknown(), "unknown");

    let probe_blank = nodes::inspect(&client, &server_blank.base).await;
    assert_eq!(probe_blank.reach, Reach::Clear);
    assert_eq!(probe_blank.node_version, None);
}

#[tokio::test]
async fn inspect_detects_tamper_cut_blackhole_and_dead() {
    let full = vec![0x42_u8; PROBE_BYTES as usize];
    let tamper_server = start_server(move |mut stream| {
        let full = full.clone();
        async move {
            let _ = read_request(&mut stream).await;
            let header = format!(
                "HTTP/1.1 200 OK\r\ncontent-length: {}\r\nx-probe-sha256: {}\r\nx-node-version: 4.1.0\r\nconnection: close\r\n\r\n",
                full.len(),
                "0".repeat(64)
            );
            let _ = stream.write_all(header.as_bytes()).await;
            let _ = stream.write_all(&full).await;
        }
    })
    .await;

    let cut_server = start_server(|mut stream| async move {
        let _ = read_request(&mut stream).await;
        let partial = vec![0x11_u8; (PROBE_BYTES / 2) as usize];
        let header = format!(
            "HTTP/1.1 200 OK\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
            partial.len()
        );
        let _ = stream.write_all(header.as_bytes()).await;
        let _ = stream.write_all(&partial).await;
    })
    .await;

    let stall_server = start_server(|mut stream| async move {
        let _ = read_request(&mut stream).await;
        let header = format!(
            "HTTP/1.1 200 OK\r\ncontent-length: {PROBE_BYTES}\r\nx-node-version: 4.2.0\r\nconnection: close\r\n\r\n"
        );
        let _ = stream.write_all(header.as_bytes()).await;
        let _ = stream.write_all(&[0x77_u8; 1024]).await;
        std::future::pending::<()>().await;
    })
    .await;

    let dead_server = start_server(|mut stream| async move {
        let _ = read_request(&mut stream).await;
        let _ = stream
            .write_all(b"HTTP/1.1 503 Service Unavailable\r\ncontent-length: 0\r\nconnection: close\r\n\r\n")
            .await;
    })
    .await;

    let closed_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let closed_base = format!("http://{}", closed_listener.local_addr().unwrap());
    drop(closed_listener);

    let client = plain_client();
    let tamper = nodes::inspect(&client, &tamper_server.base).await;
    assert_eq!(tamper.reach, Reach::Tamper);
    assert_eq!(tamper.node_version.as_deref(), Some("4.1.0"));

    let cut = nodes::inspect(&client, &cut_server.base).await;
    assert_eq!(cut.reach, Reach::Cut);

    let stalled = nodes::inspect_with(
        &client,
        &stall_server.base,
        Duration::from_secs(30),
        Duration::from_millis(200),
    )
    .await;
    assert_eq!(stalled.reach, Reach::Blackhole);
    assert_eq!(stalled.node_version.as_deref(), Some("4.2.0"));

    let dead_503 = nodes::inspect(&client, &dead_server.base).await;
    assert_eq!(dead_503.reach, Reach::Dead);

    let dead_closed = nodes::inspect(&client, &closed_base).await;
    assert_eq!(dead_closed.reach, Reach::Dead);
}

#[tokio::test]
async fn rank_probes_concurrently_prefers_clear_and_dedups_non_adjacent() {
    let barrier = Arc::new(Barrier::new(2));
    let body = vec![0x99_u8; PROBE_BYTES as usize];
    let digest = sha256_hex(&body);

    let clear_1 = start_server({
        let barrier = Arc::clone(&barrier);
        let body = body.clone();
        let digest = digest.clone();
        move |mut stream| {
            let barrier = Arc::clone(&barrier);
            let body = body.clone();
            let digest = digest.clone();
            async move {
                let _ = read_request(&mut stream).await;
                barrier.wait().await;
                let header = format!(
                    "HTTP/1.1 200 OK\r\ncontent-length: {}\r\nx-probe-sha256: {digest}\r\nconnection: close\r\n\r\n",
                    body.len()
                );
                let _ = stream.write_all(header.as_bytes()).await;
                let _ = stream.write_all(&body).await;
            }
        }
    })
    .await;

    let clear_2 = start_server(move |mut stream| {
        let barrier = Arc::clone(&barrier);
        let body = body.clone();
        let digest = digest.clone();
        async move {
            let _ = read_request(&mut stream).await;
            barrier.wait().await;
            let header = format!(
                "HTTP/1.1 200 OK\r\ncontent-length: {}\r\nx-probe-sha256: {digest}\r\nconnection: close\r\n\r\n",
                body.len()
            );
            let _ = stream.write_all(header.as_bytes()).await;
            let _ = stream.write_all(&body).await;
        }
    })
    .await;

    let dead = start_server(|mut stream| async move {
        let _ = read_request(&mut stream).await;
        let _ = stream
            .write_all(b"HTTP/1.1 503 Service Unavailable\r\ncontent-length: 0\r\nconnection: close\r\n\r\n")
            .await;
    })
    .await;

    let client = plain_client();
    let ordered = vec![
        dead.base.clone(),
        clear_1.base.clone(),
        clear_2.base.clone(),
    ];
    let ranked = tokio::time::timeout(
        Duration::from_secs(30),
        candidates::rank(
            Some(&client),
            Some(clear_2.base.clone()),
            ordered,
            Duration::from_secs(30),
            Duration::from_secs(6),
        ),
    )
    .await
    .expect("concurrent probes did not complete before deadline");

    assert_eq!(
        ranked,
        vec![
            clear_2.base.clone(),
            clear_1.base.clone(),
            dead.base.clone()
        ]
    );
}
