use crate::common;

use std::io::Cursor;
use std::net::Ipv4Addr;
use std::sync::{Arc, Mutex};

use common::{eventually, next_slice, slice, subscribe};
use image::{ImageFormat, Rgb, RgbImage};
use sc_palette::CURRENT_KEY;
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

const ARTWORK: &str = "https://i1.sndcdn.com/artworks-000-large.jpg";

fn cover_png() -> Vec<u8> {
    let image = RgbImage::from_pixel(32, 32, Rgb([210, 40, 40]));
    let mut bytes = Cursor::new(Vec::new());
    image.write_to(&mut bytes, ImageFormat::Png).unwrap();
    bytes.into_inner()
}

async fn image_server(body: Vec<u8>) -> (String, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let log = Arc::clone(&seen);
    tokio::spawn(async move {
        while let Ok((mut stream, _)) = listener.accept().await {
            let body = body.clone();
            let log = Arc::clone(&log);
            tokio::spawn(async move {
                let mut buf = [0u8; 4096];
                let n = stream.read(&mut buf).await.unwrap_or(0);
                let head = String::from_utf8_lossy(&buf[..n]);
                let path = head
                    .lines()
                    .next()
                    .and_then(|line| line.split_whitespace().nth(1))
                    .unwrap_or("")
                    .to_owned();
                log.lock().unwrap().push(path);
                let reply = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: image/png\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = stream.write_all(reply.as_bytes()).await;
                let _ = stream.write_all(&body).await;
            });
        }
    });
    (format!("http://127.0.0.1:{port}"), seen)
}

fn track() -> Value {
    json!({
        "id": 1,
        "urn": "soundcloud:tracks:1",
        "title": "Host Song",
        "duration": 60_000,
        "artwork_url": ARTWORK,
        "user": { "id": 7, "urn": "soundcloud:users:7", "username": "fixture" },
    })
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn cover_colors_reach_the_theme_accent_through_the_host() {
    let png = cover_png();
    let expected = sc_palette::decode_cover_palette(&png)
        .unwrap()
        .accent
        .unwrap();
    let (upstream, seen) = image_server(png).await;
    let fixture = common::start_custom(|_| {}, move |setup| setup.images_upstream = upstream).await;
    let cookie = fixture.login().await;
    let mut socket = fixture.socket(&cookie).await;
    let snapshot = subscribe(&mut socket, &[CURRENT_KEY]).await;
    assert_eq!(slice(&snapshot, CURRENT_KEY), &Value::Null);
    let plain = fixture.host.themes().look().accent;

    fixture
        .rpc(&cookie, "player.play", json!({ "track": track() }))
        .await;
    let current = loop {
        let value = next_slice(&mut socket, CURRENT_KEY).await;
        if !value.is_null() {
            break value;
        }
    };
    assert_eq!(
        current["cover_url"],
        "https://i1.sndcdn.com/artworks-000-t200x200.jpg"
    );
    assert_eq!(current["cover"]["accent"], expected.as_str());
    assert_eq!(
        current["scene_url"],
        "https://i1.sndcdn.com/artworks-000-t500x500.jpg"
    );
    assert!(current["scene"].is_object(), "{current}");
    assert_eq!(seen.lock().unwrap().len(), 2);
    assert_eq!(fixture.host.themes().look().accent, plain);

    fixture
        .rpc(
            &cookie,
            "settings.desktop_patch",
            json!({ "cover_accent": true }),
        )
        .await;
    eventually("cover accent applied", || async {
        fixture.host.themes().look().accent != plain
    })
    .await;

    fixture
        .rpc(
            &cookie,
            "settings.desktop_patch",
            json!({ "cover_accent": false }),
        )
        .await;
    eventually("plain accent back", || async {
        fixture.host.themes().look().accent == plain
    })
    .await;
}
