use crate::common;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use common::eventually;
use sc_api::testing::{Hit, Reply, Server, endpoints};
use sc_app::Change;
use scd_dialogs::{DialogMode, DialogRunner, DialogsConfig};
use scd_host::UI_ACTIVITY_KEY;
use serde_json::{Value, json};

const PL_URN: &str = "soundcloud:playlists:601";

fn track(id: u64) -> Value {
    json!({
        "id": id,
        "urn": format!("soundcloud:tracks:{id}"),
        "title": format!("Track {id}"),
        "duration": 180_000,
        "user": { "id": 11, "urn": "soundcloud:users:11", "username": "Artist" }
    })
}

fn playlist_reply(hit: &Hit) -> Reply {
    let path = hit.path.split('?').next().unwrap_or(&hit.path);
    match (hit.method.as_str(), path) {
        ("GET", "/me") => Reply::json(200, common::USER),
        ("GET", "/me/subscription") => Reply::json(200, r#"{"premium":true}"#),
        ("GET", "/playlists/soundcloud%3Aplaylists%3A601") => Reply::json(
            200,
            &json!({
                "id": 601,
                "urn": PL_URN,
                "title": "Coalesce Mix",
                "sharing": "public",
                "track_count": 205,
                "duration": 36_900_000,
                "user": { "id": 7, "urn": "soundcloud:users:7", "username": "loli" }
            })
            .to_string(),
        ),
        ("GET", "/playlists/soundcloud%3Aplaylists%3A601/tracks") => {
            let collection: Vec<Value> = (1u64..=205).map(track).collect();
            Reply::json(
                200,
                &json!({ "collection": collection, "has_more": false }).to_string(),
            )
        }
        _ => Reply::json(200, "{}"),
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn activity_projection_orders_items_coalesces_export_and_gates_when_hidden() {
    let api = Server::start(playlist_reply).await;
    let closed = Server::closed().await;
    let export_dir = tempfile::tempdir().unwrap();
    let export_root = export_dir.path().to_path_buf();
    let api_base = api.base.clone();

    let fixture = common::start_custom(
        |root| {
            common::legacy_files(root);
            let audio_dir = root.join("cache").join("audio");
            std::fs::create_dir_all(&audio_dir).unwrap();
            let audio = vec![b'a'; 8192];
            for id in 1u64..=205 {
                std::fs::write(
                    audio_dir.join(format!("soundcloud_tracks_{id}.audio")),
                    &audio,
                )
                .unwrap();
            }
        },
        move |setup| {
            setup.api = endpoints(&api_base, &api_base, &closed);
            setup.bases = common::bases(&api_base);
            let folder = export_root.clone();
            let runner: DialogRunner = Arc::new(move |spec| {
                let folder = folder.clone();
                Box::pin(async move {
                    match spec.mode {
                        DialogMode::Folder => {
                            std::fs::create_dir_all(&folder).unwrap();
                            Ok(vec![folder])
                        }
                        _ => Ok(Vec::new()),
                    }
                })
            });
            setup.dialogs = DialogsConfig::with_runner(runner);
        },
    )
    .await;

    let cookie = fixture.login().await;
    fixture
        .rpc(&cookie, "ui.playlist_mount", json!({ "urn": PL_URN }))
        .await;
    eventually("playlist tracks loaded", || {
        let store = fixture.host.app().store().clone();
        async move {
            store
                .get(scd_host::UI_PLAYLIST_SAVE_KEY)
                .is_some_and(|v| v.value["total"] == 205)
        }
    })
    .await;

    fixture
        .rpc(&cookie, "sleep.at_track_end", json!(null))
        .await;
    eventually("sleep item appears in ui.activity", || {
        let store = fixture.host.app().store().clone();
        async move {
            store.get(UI_ACTIVITY_KEY).is_some_and(|v| {
                v.value["total_count"] == 1 && v.value["items"][0]["kind"] == "sleep"
            })
        }
    })
    .await;

    let raw_export_publishes = Arc::new(AtomicUsize::new(0));
    let activity_publishes = Arc::new(AtomicUsize::new(0));
    let saw_ordered_items = Arc::new(AtomicBool::new(false));
    let raw_c = raw_export_publishes.clone();
    let act_c = activity_publishes.clone();
    let ord_c = saw_ordered_items.clone();
    let mut rx = fixture.host.app().store().bus().subscribe();
    let watch = tokio::spawn(async move {
        while let Ok(change) = rx.recv().await {
            if let Change::Slice(s) = change {
                match s.key.as_ref() {
                    sc_library::EXPORT_KEY => {
                        raw_c.fetch_add(1, Ordering::SeqCst);
                    }
                    UI_ACTIVITY_KEY => {
                        act_c.fetch_add(1, Ordering::SeqCst);
                        if let Some(items) = s.value["items"].as_array()
                            && items.len() >= 2
                            && items[0]["kind"] == "export"
                            && items[1]["kind"] == "sleep"
                            && s.value["lead_kind"] == "export"
                        {
                            ord_c.store(true, Ordering::SeqCst);
                        }
                    }
                    _ => {}
                }
            }
        }
    });

    let started = fixture
        .rpc(&cookie, "ui.playlist_export", json!({ "format": "m4a" }))
        .await;
    assert_eq!(started, json!(true));
    eventually("205-track export completes", || {
        let store = fixture.host.app().store().clone();
        async move {
            store
                .get(sc_library::EXPORT_KEY)
                .is_some_and(|v| v.value["status"] == "done")
        }
    })
    .await;
    tokio::time::sleep(std::time::Duration::from_millis(80)).await;
    watch.abort();

    let raw_count = raw_export_publishes.load(Ordering::SeqCst);
    let act_count = activity_publishes.load(Ordering::SeqCst);
    assert!(
        raw_count >= 100,
        "expected raw export ticks, got {raw_count}"
    );
    assert!(
        act_count < raw_count,
        "expected coalesced ui.activity publishes ({act_count}) < raw ticks ({raw_count})"
    );
    assert!(
        saw_ordered_items.load(Ordering::SeqCst),
        "expected export item ordered before sleep with leadKind=export"
    );

    fixture.host.app().set_surface("main", false);
    tokio::time::sleep(std::time::Duration::from_millis(60)).await;
    let hidden_publishes = Arc::new(AtomicUsize::new(0));
    let hidden_c = hidden_publishes.clone();
    let mut rx_hidden = fixture.host.app().store().bus().subscribe();
    let watch_hidden = tokio::spawn(async move {
        while let Ok(change) = rx_hidden.recv().await {
            if let Change::Slice(s) = change
                && s.key.as_ref() == UI_ACTIVITY_KEY
            {
                hidden_c.fetch_add(1, Ordering::SeqCst);
            }
        }
    });

    fixture.rpc(&cookie, "sleep.cancel", json!(null)).await;
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    assert_eq!(hidden_publishes.load(Ordering::SeqCst), 0);
    watch_hidden.abort();

    fixture.host.app().set_surface("main", true);
    eventually("ui.activity refreshes once on show", || {
        let store = fixture.host.app().store().clone();
        async move {
            store
                .get(UI_ACTIVITY_KEY)
                .is_some_and(|v| v.value["total_count"] == 0)
        }
    })
    .await;
}
