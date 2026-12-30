use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use sc_net::{Net, NetConfig};
use serde_json::json;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

use super::fetch::PromoFetcher;

async fn start_mock_server(
    status: u16,
    body: String,
) -> (String, Arc<AtomicUsize>, tokio::task::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let hits = Arc::new(AtomicUsize::new(0));
    let hits_bg = Arc::clone(&hits);
    let task = tokio::spawn(async move {
        loop {
            let Ok((mut stream, _)) = listener.accept().await else {
                return;
            };
            hits_bg.fetch_add(1, Ordering::SeqCst);
            let mut req = [0u8; 1024];
            let _ = stream.read(&mut req).await;
            let resp = format!(
                "HTTP/1.1 {status} OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = stream.write_all(resp.as_bytes()).await;
        }
    });
    (format!("http://{addr}/v1/index.json"), hits, task)
}

#[tokio::test]
async fn fetches_remote_index_caches_in_memory_and_persists_to_disk() {
    let payload = json!({
        "version": 1,
        "rev": "abc123",
        "updated_at": "2026-12-30T00:00:00Z",
        "campaigns": [
            { "id": "ny-2027", "priority": 100, "theme": "newyear" }
        ]
    })
    .to_string();
    let (url, hits, task) = start_mock_server(200, payload).await;
    let dir = tempfile::tempdir().unwrap();
    let cache_dir = dir.path().join("cache");
    let net = Net::new(NetConfig::new(dir.path(), &cache_dir)).unwrap();
    let fetcher =
        PromoFetcher::with_direct_url(net.clone(), url, &cache_dir, Duration::from_secs(60));

    let first = fetcher.list().await;
    assert_eq!(first.campaigns.len(), 1);
    assert_eq!(first.campaigns[0]["id"], "ny-2027");
    assert_eq!(hits.load(Ordering::SeqCst), 1);

    let second = fetcher.list().await;
    assert_eq!(second, first);
    assert_eq!(hits.load(Ordering::SeqCst), 1);

    let (dead_url, _, dead_task) = start_mock_server(404, "not found".to_owned()).await;
    let cold_fetcher =
        PromoFetcher::with_direct_url(net, dead_url, &cache_dir, Duration::from_secs(60));
    let fallback = cold_fetcher.list().await;
    assert_eq!(fallback.campaigns.len(), 1);
    assert_eq!(fallback.campaigns[0]["id"], "ny-2027");

    task.abort();
    dead_task.abort();
}

#[tokio::test]
async fn fails_soft_to_empty_list_on_404_without_cache() {
    let (url, hits, task) = start_mock_server(404, "missing".to_owned()).await;
    let dir = tempfile::tempdir().unwrap();
    let cache_dir = dir.path().join("cache");
    let net = Net::new(NetConfig::new(dir.path(), &cache_dir)).unwrap();
    let fetcher = PromoFetcher::with_direct_url(net, url, &cache_dir, Duration::from_secs(60));

    let res = fetcher.list().await;
    assert!(res.campaigns.is_empty());
    assert_eq!(hits.load(Ordering::SeqCst), 1);
    task.abort();
}

#[tokio::test]
async fn concurrent_cold_calls_serialize_into_single_network_fetch() {
    let payload = json!({
        "version": 1,
        "campaigns": [{ "id": "ny-2027", "priority": 100, "theme": "newyear" }]
    })
    .to_string();
    let (url, hits, task) = start_mock_server(200, payload).await;
    let dir = tempfile::tempdir().unwrap();
    let cache_dir = dir.path().join("cache");
    let net = Net::new(NetConfig::new(dir.path(), &cache_dir)).unwrap();
    let fetcher = PromoFetcher::with_direct_url(net, url, &cache_dir, Duration::from_secs(60));

    let (a, b, c, d) = tokio::join!(
        fetcher.list(),
        fetcher.list(),
        fetcher.list(),
        fetcher.list(),
    );
    assert_eq!(hits.load(Ordering::SeqCst), 1);
    assert_eq!(a.campaigns.len(), 1);
    assert_eq!(a, b);
    assert_eq!(b, c);
    assert_eq!(c, d);
    task.abort();
}
