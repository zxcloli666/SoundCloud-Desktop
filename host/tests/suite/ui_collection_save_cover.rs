use crate::common;

use std::net::Ipv4Addr;
use std::path::PathBuf;
use std::sync::Arc;

use common::eventually;
use common::media_files::minimal_png;
use sc_api::testing::{Hit, Reply, Server, endpoints};
use scd_dialogs::{DialogMode, DialogRunner, DialogsConfig};
use serde_json::json;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

async fn start_image_relay(png: Vec<u8>) -> (String, tokio::task::JoinHandle<()>) {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let task = tokio::spawn(async move {
        loop {
            let Ok((mut stream, _)) = listener.accept().await else {
                return;
            };
            let png = png.clone();
            tokio::spawn(async move {
                let mut buf = [0u8; 2048];
                let _ = stream.read(&mut buf).await;
                let head = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: image/png\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    png.len()
                );
                let _ = stream.write_all(head.as_bytes()).await;
                let _ = stream.write_all(&png).await;
            });
        }
    });
    (format!("http://127.0.0.1:{port}"), task)
}

fn save_dialog(dest: PathBuf) -> DialogsConfig {
    let runner: DialogRunner = Arc::new(move |spec| {
        let dest = dest.clone();
        Box::pin(async move {
            assert_eq!(spec.mode, DialogMode::Save);
            Ok(vec![dest])
        })
    });
    DialogsConfig::with_runner(runner)
}

fn api_answer(hit: &Hit) -> Reply {
    let path = hit.path.split('?').next().unwrap_or("");
    match path {
        "/me" => Reply::json(200, common::USER),
        "/me/subscription" => Reply::json(200, r#"{"premium":false}"#),
        "/me/likes/tracks" => Reply::json(
            200,
            &json!({
                "collection": [{
                    "id": 901,
                    "urn": "soundcloud:tracks:901",
                    "title": "Cover Track",
                    "duration": 180_000,
                    "artwork_url": "https://i1.sndcdn.com/artworks-cover901-large.png",
                    "user": {
                        "id": 11,
                        "urn": "soundcloud:users:11",
                        "username": "Artist"
                    }
                }],
                "has_more": false
            })
            .to_string(),
        ),
        _ => Reply::json(200, "{}"),
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn save_cover_pick_downloads_and_writes_cover_image_file() {
    let png = minimal_png();
    let (img_base, img_task) = start_image_relay(png.clone()).await;
    let api = Server::start(api_answer).await;
    let closed = Server::closed().await;
    let out_dir = tempfile::tempdir().unwrap();
    let dest = out_dir.path().join("saved-cover.png");
    let dest_for_dialog = dest.clone();
    let api_base = api.base.clone();

    let fixture = common::start_custom(common::legacy_files, move |setup| {
        setup.api = endpoints(&api_base, &api_base, &closed);
        setup.bases = common::bases(&api_base);
        setup.images_upstream = img_base;
        setup.dialogs = save_dialog(dest_for_dialog);
    })
    .await;
    let cookie = fixture.login().await;

    eventually("auth validated", || {
        let store = fixture.host.app().store().clone();
        async move {
            store
                .get(sc_auth::SLICE_KEY)
                .is_some_and(|v| v.value["validated"] == true)
        }
    })
    .await;

    fixture
        .rpc(
            &cookie,
            "ui.library_mount",
            json!({ "mode": "collection", "section": "likes" }),
        )
        .await;
    eventually("track entity populated", || {
        let store = fixture.host.app().store().clone();
        async move { store.get("track:soundcloud:tracks:901").is_some() }
    })
    .await;

    let saved = fixture
        .rpc(
            &cookie,
            "library.save_cover_pick",
            json!({
                "urn": "soundcloud:tracks:901",
                "dialog": { "title": "Save cover", "label": "Image" }
            }),
        )
        .await;
    assert_eq!(saved, json!(dest.to_string_lossy().as_ref()));
    assert!(dest.is_file());
    assert_eq!(std::fs::read(&dest).unwrap(), png);

    img_task.abort();
    drop(api);
}
