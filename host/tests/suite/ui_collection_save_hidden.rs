use crate::common;

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use common::eventually;
use sc_api::testing::{Hit, Reply, Server, endpoints};
use sc_app::Change;
use scd_dialogs::{DialogMode, DialogRunner, DialogsConfig};
use scd_host::{UI_ALBUM_SAVE_KEY, UI_PLAYLIST_SAVE_KEY, UI_TOASTS_KEY};
use serde_json::{Value, json};

const PL_URN: &str = "soundcloud:playlists:501";

fn track(id: u64, title: &str, artist: &str) -> Value {
    json!({
        "id": id,
        "urn": format!("soundcloud:tracks:{id}"),
        "title": title,
        "duration": 200_000,
        "artwork_url": "",
        "user": {
            "id": id + 100,
            "urn": format!("soundcloud:users:{}", id + 100),
            "username": artist,
        }
    })
}

fn folder_dialogs(dir: PathBuf) -> DialogsConfig {
    let runner: DialogRunner = Arc::new(move |spec| {
        let dir = dir.clone();
        Box::pin(async move {
            assert_eq!(spec.mode, DialogMode::Folder);
            std::fs::create_dir_all(&dir).unwrap();
            Ok(vec![dir])
        })
    });
    DialogsConfig::with_runner(runner)
}

fn seed_audio(dir: &std::path::Path, id: u64) {
    let folder = dir.join("cache").join("audio");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(
        folder.join(format!("soundcloud_tracks_{id}.audio")),
        vec![b'a'; 8192],
    )
    .unwrap();
}

fn playlist_reply(hit: &Hit) -> Reply {
    let path = hit.path.split('?').next().unwrap_or(&hit.path);
    match (hit.method.as_str(), path) {
        ("GET", "/me") => Reply::json(200, common::USER),
        ("GET", "/me/subscription") => Reply::json(200, r#"{"premium":true}"#),
        ("GET", "/playlists/soundcloud%3Aplaylists%3A501") => Reply::json(
            200,
            &json!({
                "id": 501,
                "urn": PL_URN,
                "title": "Night Drive",
                "sharing": "public",
                "track_count": 2,
                "duration": 400_000,
                "user": { "id": 7, "urn": "soundcloud:users:7", "username": "loli" }
            })
            .to_string(),
        ),
        ("GET", "/playlists/soundcloud%3Aplaylists%3A501/tracks") => Reply::json(
            200,
            &json!({
                "collection": [
                    track(101, "Nightcall", "Kavinsky"),
                    track(102, "Acid Rain", "Lorn"),
                ],
                "has_more": false,
            })
            .to_string(),
        ),
        _ => Reply::json(200, "{}"),
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn hidden_window_during_export_publishes_zero_save_slices_and_shows_toast_on_return() {
    let api = Server::start(playlist_reply).await;
    let closed = Server::closed().await;
    let export_dir = tempfile::tempdir().unwrap();
    let export_root = export_dir.path().to_path_buf();
    let api_base = api.base.clone();
    let fixture = common::start_custom(
        |root| {
            common::legacy_files(root);
            seed_audio(root, 101);
            seed_audio(root, 102);
        },
        move |setup| {
            setup.api = endpoints(&api_base, &api_base, &closed);
            setup.bases = common::bases(&api_base);
            setup.dialogs = folder_dialogs(export_root.clone());
        },
    )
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
        .rpc(&cookie, "ui.playlist_mount", json!({ "urn": PL_URN }))
        .await;
    eventually("playlist mounted", || {
        let store = fixture.host.app().store().clone();
        async move {
            store
                .get(UI_PLAYLIST_SAVE_KEY)
                .is_some_and(|v| v.value["total"] == 2)
        }
    })
    .await;

    fixture.host.app().set_surface("main", false);
    tokio::time::sleep(std::time::Duration::from_millis(60)).await;

    let save_publishes = Arc::new(AtomicUsize::new(0));
    let toast_publishes = Arc::new(AtomicUsize::new(0));
    let save_counter = save_publishes.clone();
    let toast_counter = toast_publishes.clone();
    let mut rx = fixture.host.app().store().bus().subscribe();
    let watch = tokio::spawn(async move {
        while let Ok(change) = rx.recv().await {
            if let Change::Slice(s) = change {
                let k = s.key.as_ref();
                if k == UI_PLAYLIST_SAVE_KEY || k == UI_ALBUM_SAVE_KEY {
                    save_counter.fetch_add(1, Ordering::SeqCst);
                } else if k == UI_TOASTS_KEY {
                    toast_counter.fetch_add(1, Ordering::SeqCst);
                }
            }
        }
    });

    let started = fixture
        .rpc(&cookie, "ui.playlist_export", json!({ "format": "m4a" }))
        .await;
    assert_eq!(started, json!(true));

    eventually("export finishes while hidden", || {
        let store = fixture.host.app().store().clone();
        async move {
            store
                .get(sc_library::EXPORT_KEY)
                .is_some_and(|v| v.value["status"] == "done")
        }
    })
    .await;
    tokio::time::sleep(std::time::Duration::from_millis(80)).await;

    assert_eq!(save_publishes.load(Ordering::SeqCst), 0);
    assert_eq!(toast_publishes.load(Ordering::SeqCst), 0);
    watch.abort();

    fixture.host.app().set_surface("main", true);
    eventually("end toast shows on return", || {
        let store = fixture.host.app().store().clone();
        async move {
            store.get(UI_TOASTS_KEY).is_some_and(|v| {
                v.value.as_array().is_some_and(|arr| {
                    arr.iter().any(|t| {
                        t["key"] == "library.export_done" && t["action_key"] == "export_reveal"
                    })
                })
            })
        }
    })
    .await;
}
