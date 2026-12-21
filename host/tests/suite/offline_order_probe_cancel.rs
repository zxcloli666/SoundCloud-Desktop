use crate::common;
#[allow(dead_code)]
use crate::offline_support;

use std::net::Ipv4Addr;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use common::{eventually, next_slice, subscribe};
use offline_support::{sample_track, write_audio};
use sc_api::testing::{Server, endpoints};
use sc_cache::Cache;
use serde_json::json;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::Notify;

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn offline_custom_reorder_and_try_online_probe_update_slices_and_bypass() {
    let fixture = common::start().await;
    let cookie = fixture.login().await;
    let cache = fixture.host.app().state::<Cache>().clone();
    let audio_dir = fixture.dir.path().join("cache").join("audio");

    let t1 = sample_track(301, "Alpha", "Nova", 200_000);
    let t2 = sample_track(302, "Beta", "Kestrel", 180_000);
    let t3 = sample_track(303, "Gamma", "Vesper", 220_000);
    write_audio(&audio_dir, 301, 16_384);
    write_audio(&audio_dir, 302, 16_384);
    write_audio(&audio_dir, 303, 16_384);
    cache.offline_remember_tracks(vec![t1, t2, t3]);
    cache.refresh_saved();

    let mut socket = fixture.socket(&cookie).await;
    subscribe(&mut socket, &["ui.offline_list", sc_api::HOSTS_KEY]).await;

    fixture
        .rpc(&cookie, "ui.offline_mount", json!({ "active": true }))
        .await;
    fixture
        .rpc(
            &cookie,
            "ui.offline_set_section",
            json!({ "section": "cached" }),
        )
        .await;
    eventually("cached list populated", || {
        let store = fixture.host.app().store().clone();
        async move {
            store
                .get("ui.offline_list")
                .is_some_and(|s| s.value["total"] == 3)
        }
    })
    .await;

    let custom_order = vec![
        "soundcloud:tracks:303",
        "soundcloud:tracks:301",
        "soundcloud:tracks:302",
    ];
    fixture
        .rpc(
            &cookie,
            "ui.offline_reorder",
            json!({ "urns": custom_order }),
        )
        .await;
    eventually("custom drag order applied to list", || {
        let store = fixture.host.app().store().clone();
        async move {
            store.get("ui.offline_list").is_some_and(|s| {
                s.value["items"]
                    == json!([
                        "soundcloud:tracks:303",
                        "soundcloud:tracks:301",
                        "soundcloud:tracks:302"
                    ])
            })
        }
    })
    .await;
    let offline_slice = fixture
        .host
        .app()
        .store()
        .get(sc_cache::OFFLINE_KEY)
        .unwrap()
        .value;
    assert_eq!(
        offline_slice["cache_order"],
        json!([
            "soundcloud:tracks:303",
            "soundcloud:tracks:301",
            "soundcloud:tracks:302"
        ])
    );

    fixture
        .rpc(
            &cookie,
            "api.set_offline_bypass",
            json!({ "enabled": true }),
        )
        .await;
    loop {
        let hosts = next_slice(&mut socket, sc_api::HOSTS_KEY).await;
        if hosts["offline_bypass"] == true {
            break;
        }
    }

    let online = fixture
        .rpc(&cookie, "ui.offline_try_online", json!(null))
        .await;
    assert_eq!(online, json!(true));
    loop {
        let hosts = next_slice(&mut socket, sc_api::HOSTS_KEY).await;
        if hosts["offline_bypass"] == false {
            break;
        }
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn bulk_cache_cancel_stops_in_flight_downloads() {
    let gate_entered = Arc::new(Notify::new());
    let gate_release = Arc::new(Notify::new());
    let stream_hits = Arc::new(AtomicUsize::new(0));
    let entered = Arc::clone(&gate_entered);
    let release = Arc::clone(&gate_release);
    let hits = Arc::clone(&stream_hits);

    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let server_base = format!("http://127.0.0.1:{port}");
    let wav = common::media_files::wav_bytes(1.0);
    let server_task = tokio::spawn(async move {
        loop {
            let Ok((mut stream, _)) = listener.accept().await else {
                return;
            };
            let entered = Arc::clone(&entered);
            let release = Arc::clone(&release);
            let hits = Arc::clone(&hits);
            let wav = wav.clone();
            tokio::spawn(async move {
                let mut buf = [0u8; 4096];
                let n = stream.read(&mut buf).await.unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]);
                let raw_path = req
                    .lines()
                    .next()
                    .and_then(|line| line.split_whitespace().nth(1))
                    .unwrap_or("");
                let path = raw_path.split('?').next().unwrap_or("");
                if path == "/me" {
                    let body = common::USER.as_bytes();
                    let head = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        body.len()
                    );
                    let _ = stream.write_all(head.as_bytes()).await;
                    let _ = stream.write_all(body).await;
                    return;
                }
                if path == "/me/subscription" {
                    let body = br#"{"premium":false}"#;
                    let head = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        body.len()
                    );
                    let _ = stream.write_all(head.as_bytes()).await;
                    let _ = stream.write_all(body).await;
                    return;
                }
                if path.starts_with("/tracks/") && path.ends_with("/stream") {
                    let n = hits.fetch_add(1, Ordering::SeqCst);
                    if n == 0 {
                        entered.notify_one();
                        release.notified().await;
                    }
                    let head = "HTTP/1.1 307 Temporary Redirect\r\nLocation: /audio/1\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
                    let _ = stream.write_all(head.as_bytes()).await;
                    return;
                }
                if path == "/audio/1" {
                    let head = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: audio/wav\r\nX-Audio-Quality: hq\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        wav.len()
                    );
                    let _ = stream.write_all(head.as_bytes()).await;
                    let _ = stream.write_all(&wav).await;
                    return;
                }
                let _ = stream
                    .write_all(b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{}")
                    .await;
            });
        }
    });

    let closed = Server::closed().await;
    let base_for_setup = server_base.clone();
    let fixture = common::start_custom(common::legacy_files, move |setup| {
        setup.api = endpoints(&base_for_setup, &base_for_setup, &closed);
        setup.bases = common::bases(&base_for_setup);
    })
    .await;
    let cookie = fixture.login().await;

    let cache = fixture.host.app().state::<Cache>().clone();
    let tracks: Vec<_> = (401..=406)
        .map(|id| sample_track(id, &format!("Bulk {id}"), "Nova", 200_000))
        .collect();
    cache.offline_remember_liked(tracks, true, false);
    cache.refresh_saved();

    fixture
        .rpc(&cookie, "ui.offline_mount", json!({ "active": true }))
        .await;
    eventually("offline head ready before bulk", || {
        let store = fixture.host.app().store().clone();
        async move {
            store
                .get("ui.offline_head")
                .is_some_and(|s| s.value["loading"] == false)
        }
    })
    .await;

    let started = fixture
        .rpc(&cookie, "ui.offline_start_cache_likes", json!(null))
        .await;
    assert_eq!(started, json!(6));

    tokio::time::timeout(std::time::Duration::from_secs(10), gate_entered.notified())
        .await
        .expect("bulk cache reached first track stream");

    eventually("bulk slice active", || {
        let store = fixture.host.app().store().clone();
        async move {
            store
                .get(sc_cache::BULK_KEY)
                .is_some_and(|s| s.value["active"].is_object() && s.value["active"]["total"] == 6)
        }
    })
    .await;

    fixture.rpc(&cookie, "cache.bulk_cancel", json!(null)).await;
    gate_release.notify_waiters();

    eventually("bulk cache finishes cancelled", || {
        let store = fixture.host.app().store().clone();
        async move {
            store.get(sc_cache::BULK_KEY).is_some_and(|s| {
                s.value["active"].is_null() && s.value["finished"]["phase"] == "cancelled"
            })
        }
    })
    .await;

    let total_hits = stream_hits.load(Ordering::SeqCst);
    assert!(
        total_hits < 6,
        "bulk cancel should stop remaining tracks, got {total_hits} stream hits"
    );
    assert!(!cache.is_cached("soundcloud:tracks:406"));
    server_task.abort();
}
