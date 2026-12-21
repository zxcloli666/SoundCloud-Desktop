use crate::common;

use std::net::TcpListener;
use std::sync::Arc;

use bytes::Bytes;
use common::{eventually, next_slice, slice, subscribe};
use futures_util::future::BoxFuture;
use scd_obs::{Cover, Covers, ObsConfig, SLICE_KEY};
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

struct NoCovers;

impl Covers for NoCovers {
    fn fetch(&self, _url: &str) -> BoxFuture<'static, Option<Cover>> {
        Box::pin(async {
            Some(Cover {
                content_type: "image/png".to_owned(),
                data: Bytes::from_static(b"png"),
            })
        })
    }
}

fn track() -> Value {
    json!({
        "id": 1,
        "urn": "soundcloud:tracks:1",
        "title": "Host Song",
        "duration": 60_000,
        "permalink_url": "https://soundcloud.com/fixture/host-song?utm=1",
        "user": { "id": 7, "urn": "soundcloud:users:7", "username": "fixture" },
    })
}

fn free_port() -> u16 {
    TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

async fn get(port: u16, path: &str) -> String {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    let head = format!("GET {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n");
    stream.write_all(head.as_bytes()).await.unwrap();
    let mut raw = String::new();
    stream.read_to_string(&mut raw).await.unwrap();
    raw.split_once("\r\n\r\n")
        .map(|(_, body)| body.to_owned())
        .unwrap_or_default()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn overlay_server_and_text_file_follow_player_and_settings_through_the_host() {
    let fixture = common::start_custom(
        |_| {},
        |setup| setup.obs = ObsConfig::custom(Arc::new(NoCovers)),
    )
    .await;
    let cookie = fixture.login().await;
    let mut socket = fixture.socket(&cookie).await;
    let snapshot = subscribe(&mut socket, &[SLICE_KEY]).await;
    assert_eq!(slice(&snapshot, SLICE_KEY)["running"], false);

    let port = free_port();
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("now.txt");
    fixture
        .rpc(
            &cookie,
            "settings.desktop_patch",
            json!({
                "obs_enabled": true,
                "obs_port": port,
                "obs_txt": true,
                "obs_txt_path": file.to_str().unwrap(),
                "obs_template": "{title} by {artist}",
            }),
        )
        .await;
    eventually("server running", || async {
        fixture.host.obs().status().running
    })
    .await;
    assert_eq!(fixture.host.obs().status().port, port);
    loop {
        let status = next_slice(&mut socket, SLICE_KEY).await;
        if status["running"] == true {
            assert_eq!(status["port"], port);
            break;
        }
    }

    fixture
        .rpc(&cookie, "player.play", json!({ "track": track() }))
        .await;
    eventually("track served", || async {
        let body: Value = serde_json::from_str(&get(port, "/np.json").await).unwrap_or_default();
        body["title"] == "Host Song" && body["artist"] == "fixture"
    })
    .await;
    eventually("text file written", || async {
        std::fs::read_to_string(&file).is_ok_and(|text| text == "Host Song by fixture")
    })
    .await;
    assert_eq!(get(port, "/np.txt").await, "Host Song by fixture");

    fixture
        .rpc(
            &cookie,
            "settings.desktop_patch",
            json!({ "obs_hide_paused": true }),
        )
        .await;
    fixture.rpc(&cookie, "player.pause", json!(null)).await;
    eventually("text cleared on pause", || async {
        std::fs::read_to_string(&file).is_ok_and(|text| text.is_empty())
    })
    .await;

    fixture
        .rpc(
            &cookie,
            "settings.desktop_patch",
            json!({ "obs_server": false }),
        )
        .await;
    eventually("server stopped", || async {
        !fixture.host.obs().status().running
    })
    .await;
    assert!(TcpStream::connect(("127.0.0.1", port)).await.is_err());
}
