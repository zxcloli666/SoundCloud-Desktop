use crate::common;

use std::path::PathBuf;
use std::sync::Arc;

use common::eventually;
use sc_api::testing::{Hit, Reply, Server, endpoints};
use scd_dialogs::{DialogMode, DialogRunner, DialogsConfig};
use scd_host::{UI_PLAYLIST_SAVE_KEY, UI_TOASTS_KEY};
use scd_opener::OpenAction;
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

fn seed_audio(dir: &std::path::Path, id: u64, liked: bool) {
    let sub = if liked { "audio_liked" } else { "audio" };
    let folder = dir.join("cache").join(sub);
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
async fn export_end_toast_appears_with_reveal_action_and_reaches_opener() {
    let api = Server::start(playlist_reply).await;
    let closed = Server::closed().await;
    let export_dir = tempfile::tempdir().unwrap();
    let export_root = export_dir.path().to_path_buf();
    let api_base = api.base.clone();
    let fixture = common::start_custom(
        |root| {
            common::legacy_files(root);
            seed_audio(root, 101, true);
            seed_audio(root, 102, false);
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

    eventually("playlist save view loaded", || {
        let store = fixture.host.app().store().clone();
        async move {
            store
                .get(UI_PLAYLIST_SAVE_KEY)
                .is_some_and(|v| v.value["total"] == 2 && v.value["saved"] == 1)
        }
    })
    .await;

    let uq_bytes = fixture
        .host
        .app()
        .store()
        .get(UI_PLAYLIST_SAVE_KEY)
        .unwrap()
        .value["estimated_bytes"]
        .as_u64()
        .unwrap();
    assert_eq!(uq_bytes, 400 * 32_000);

    fixture
        .rpc(&cookie, "settings.patch", json!({ "stream_quality": "sq" }))
        .await;
    eventually("size estimate reflects sq quality", || {
        let store = fixture.host.app().store().clone();
        async move {
            store
                .get(UI_PLAYLIST_SAVE_KEY)
                .is_some_and(|v| v.value["estimated_bytes"] == 400 * 20_000)
        }
    })
    .await;

    fixture
        .rpc(
            &cookie,
            "ui.collection_set_export_format",
            json!({ "format": "mp3" }),
        )
        .await;
    let after_fmt = fixture
        .host
        .app()
        .store()
        .get(UI_PLAYLIST_SAVE_KEY)
        .unwrap()
        .value;
    assert_eq!(after_fmt["mp3_supported"], false);
    assert_eq!(after_fmt["export_format"], "m4a");

    let mut watch_rx = fixture.host.app().store().bus().subscribe();
    let seen_active = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let seen_flag = seen_active.clone();
    let watch_task = tokio::spawn(async move {
        loop {
            match watch_rx.recv().await {
                Ok(sc_app::Change::Slice(msg))
                    if msg.key.as_ref() == UI_PLAYLIST_SAVE_KEY
                        && msg.value["export_active"] == true
                        && msg.value["export_busy"] == false =>
                {
                    seen_flag.store(true, std::sync::atomic::Ordering::SeqCst);
                    break;
                }
                Ok(_) | Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => {}
                Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
            }
        }
    });

    let started = fixture
        .rpc(
            &cookie,
            "ui.playlist_export",
            json!({ "format": "m4a", "dialog": { "title": "Where to save" } }),
        )
        .await;
    assert_eq!(started, json!(true));

    eventually("export end toast appears with reveal action", || {
        let store = fixture.host.app().store().clone();
        async move {
            store.get(UI_TOASTS_KEY).is_some_and(|v| {
                v.value.as_array().is_some_and(|arr| {
                    arr.iter().any(|t| {
                        t["key"] == "library.export_done"
                            && t["tone"] == "ok"
                            && t["action_key"] == "export_reveal"
                            && t["text"] == "Night Drive"
                            && t["badge"] == "M4A"
                            && t["counts"]
                                == json!({ "ok": 2, "total": 2, "failed": 0, "skipped": 0 })
                    })
                })
            })
        }
    })
    .await;

    let export_slice = fixture
        .host
        .app()
        .store()
        .get(sc_library::EXPORT_KEY)
        .unwrap()
        .value;
    assert_eq!(export_slice["has_file"], true);
    assert!(export_slice.get("firstPath").is_none());
    assert_eq!(
        export_slice["scope"],
        sc_library::ListKey::PlaylistTracks {
            urn: PL_URN.to_owned(),
        }
        .id()
    );

    let revealed = fixture
        .rpc(&cookie, "library.export_reveal", json!(null))
        .await;
    assert_eq!(revealed, json!(true));

    let actions = fixture.opened.lock().unwrap().clone();
    assert_eq!(actions.len(), 1);
    match &actions[0] {
        OpenAction::Reveal(path) => {
            let expected = std::fs::canonicalize(export_dir.path().join("Night Drive")).unwrap();
            assert_eq!(path.parent(), Some(expected.as_path()));
            assert!(path.exists());
        }
        other => panic!("expected reveal action, got {other:?}"),
    }

    let _ = tokio::time::timeout(std::time::Duration::from_secs(2), watch_task).await;
    assert!(
        seen_active.load(std::sync::atomic::Ordering::SeqCst),
        "playlist save slice should report exportActive=true and exportBusy=false during its own export"
    );
}
