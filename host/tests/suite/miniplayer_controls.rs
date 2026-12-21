use crate::common;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use common::eventually;
use sc_api::testing::{Hit, Reply, Server, endpoints};
use sc_app::Change;
use scd_miniplayer::{MiniPlayerAction, MiniPlayerModel, RuntimeOverrides, now_epoch_ms};
use scd_tray::TrayShellEvent;
use serde_json::{Value, json};
use tokio::sync::broadcast;

fn track(id: u32, title: &str) -> Value {
    json!({
        "id": id,
        "urn": format!("soundcloud:tracks:{id}"),
        "title": title,
        "duration": 200_000,
        "user": { "id": 7, "urn": "soundcloud:users:7", "username": "fixture" }
    })
}

async fn next_event(bus: &mut broadcast::Receiver<Change>, wanted: &str) -> Value {
    let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
    loop {
        let left = deadline.saturating_duration_since(tokio::time::Instant::now());
        assert!(!left.is_zero(), "timed out waiting for event {wanted}");
        match tokio::time::timeout(left, bus.recv()).await.unwrap() {
            Ok(Change::Event(ev)) if ev.name.as_ref() == wanted => return (*ev.payload).clone(),
            Ok(_) | Err(broadcast::error::RecvError::Lagged(_)) => continue,
            Err(broadcast::error::RecvError::Closed) => panic!("bus closed waiting for {wanted}"),
        }
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn miniplayer_actions_drive_player_library_picker_and_opacity_solid_settings() {
    let requests: Arc<Mutex<Vec<(String, String)>>> = Arc::default();
    let recorded = requests.clone();
    let api = Server::start(move |hit: &Hit| {
        let path = hit.path.split('?').next().unwrap_or_default().to_owned();
        recorded
            .lock()
            .unwrap()
            .push((hit.method.clone(), path.clone()));
        match (hit.method.as_str(), path.as_str()) {
            ("POST", p) if p.starts_with("/superlikes/") => {
                Reply::json(200, r#"{"used":1,"limit":5}"#)
            }
            ("GET", "/superlikes/quota") => Reply::json(200, r#"{"used":0,"limit":5}"#),
            ("GET", "/superlikes") => Reply::json(200, r#"{"collection":[],"next_href":null}"#),
            _ => common::answer(hit),
        }
    })
    .await;
    let status = Server::closed().await;
    let api_base = api.base.clone();
    let fixture = common::start_custom(common::legacy_files, move |setup| {
        setup.api = endpoints(&api_base, &api_base, &status);
        setup.bases = common::bases(&api_base);
    })
    .await;
    let app = fixture.host.app();
    let store = app.store();
    let cookie = fixture.login().await;

    fixture
        .rpc(
            &cookie,
            "player.play",
            json!({
                "track": track(1, "First"),
                "queue": [track(1, "First"), track(2, "Second")]
            }),
        )
        .await;
    eventually("track 1 active", || async {
        store
            .get("player.now")
            .is_some_and(|s| s.value["track"] == "soundcloud:tracks:1")
    })
    .await;

    fixture
        .host
        .execute_miniplayer_action(MiniPlayerAction::Seek(82.0));
    eventually("seek applied", || async {
        store
            .get("player.clock")
            .and_then(|s| s.value["pos"].as_f64())
            .is_some_and(|pos| (pos - 82.0).abs() < 2.0)
    })
    .await;

    fixture
        .host
        .execute_miniplayer_action(MiniPlayerAction::SetVolume(42));
    eventually("volume applied", || async {
        store
            .get("player.now")
            .is_some_and(|s| s.value["volume"] == 42)
    })
    .await;

    fixture
        .host
        .execute_miniplayer_action(MiniPlayerAction::ToggleShuffle);
    eventually("shuffle on", || async {
        store
            .get("player.queue")
            .is_some_and(|s| s.value["shuffle"] == true)
    })
    .await;
    fixture
        .host
        .execute_miniplayer_action(MiniPlayerAction::ToggleShuffle);
    eventually("shuffle off", || async {
        store
            .get("player.queue")
            .is_some_and(|s| s.value["shuffle"] == false)
    })
    .await;

    fixture
        .host
        .execute_miniplayer_action(MiniPlayerAction::ToggleRepeat);
    eventually("repeat changed", || async {
        store
            .get("player.queue")
            .is_some_and(|s| s.value["repeat"] != "off")
    })
    .await;

    fixture
        .host
        .execute_miniplayer_action(MiniPlayerAction::Next);
    eventually("advanced to track 2", || async {
        store
            .get("player.now")
            .is_some_and(|s| s.value["track"] == "soundcloud:tracks:2")
    })
    .await;

    fixture
        .host
        .execute_miniplayer_action(MiniPlayerAction::Seek(0.0));
    fixture
        .host
        .execute_miniplayer_action(MiniPlayerAction::Prev);
    eventually("returned to track 1", || async {
        store
            .get("player.now")
            .is_some_and(|s| s.value["track"] == "soundcloud:tracks:1")
    })
    .await;

    let urn = "soundcloud:tracks:1".to_owned();
    let reaction_key = format!("reaction:{urn}");
    fixture
        .host
        .execute_miniplayer_action(MiniPlayerAction::ToggleLike {
            urn: urn.clone(),
            on: true,
        });
    eventually("liked reaction", || async {
        store
            .get(&reaction_key)
            .is_some_and(|s| s.value["liked"] == true)
    })
    .await;

    fixture
        .host
        .execute_miniplayer_action(MiniPlayerAction::ToggleSuperlike {
            urn: urn.clone(),
            on: true,
        });
    eventually("superliked reaction", || async {
        store
            .get(&reaction_key)
            .is_some_and(|s| s.value["superliked"] == true)
    })
    .await;

    fixture
        .host
        .execute_miniplayer_action(MiniPlayerAction::ToggleDislike {
            urn: urn.clone(),
            on: true,
        });
    eventually("disliked reaction", || async {
        store
            .get(&reaction_key)
            .is_some_and(|s| s.value["disliked"] == true)
    })
    .await;

    let mut bus = store.bus().subscribe();
    let mut shell_events = fixture.host.tray().shell_events();
    fixture
        .host
        .execute_miniplayer_action(MiniPlayerAction::OpenPlaylistPicker { urn: urn.clone() });
    let picked = next_event(&mut bus, scd_host::OPEN_PLAYLIST_PICKER_EVENT).await;
    assert_eq!(picked["urn"], urn);
    let shell_ev = tokio::time::timeout(Duration::from_secs(5), shell_events.recv())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(shell_ev, TrayShellEvent::ShowWindow);

    fixture
        .rpc(
            &cookie,
            "settings.desktop_patch",
            json!({ "mini_player_opacity": 0.45, "mini_player_solid": false }),
        )
        .await;
    let rt = RuntimeOverrides::desktop_default();
    let translucent = MiniPlayerModel::from_store(store, now_epoch_ms(), &rt);
    assert_eq!(translucent.opacity, Some(0.45));
    assert!(!translucent.solid);
    assert!((translucent.effective_alpha() - 0.45).abs() < 1e-4);

    fixture
        .rpc(
            &cookie,
            "settings.desktop_patch",
            json!({ "mini_player_solid": true }),
        )
        .await;
    let solid = MiniPlayerModel::from_store(store, now_epoch_ms(), &rt);
    assert!(solid.solid);
    assert_eq!(solid.effective_alpha(), 1.0);

    eventually("reaction HTTP requests", || {
        let requests = Arc::clone(&requests);
        async move {
            let seen = requests.lock().unwrap();
            seen.iter()
                .any(|(m, p)| m == "POST" && p.starts_with("/likes/tracks/"))
                && seen
                    .iter()
                    .any(|(m, p)| m == "POST" && p.starts_with("/superlikes/"))
                && seen
                    .iter()
                    .any(|(m, p)| m == "POST" && p.starts_with("/dislikes/"))
        }
    })
    .await;
    drop(fixture);
    drop(api);
}
