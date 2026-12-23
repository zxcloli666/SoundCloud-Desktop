use crate::common;

use std::sync::{Arc, Mutex};

use common::eventually;
use sc_api::testing::{Hit, Reply, Server, endpoints};
use sc_library::{Library, ListKey};
use scd_host::{UI_CONTEXT_MENU_KEY, UI_TOASTS_KEY};
use serde_json::{Value, json};

const PLAYLIST_URN: &str = "soundcloud:playlists:501";
const TRACK_1: &str = "soundcloud:tracks:101";
const TRACK_2: &str = "soundcloud:tracks:102";

fn track(id: u64, title: &str) -> Value {
    json!({
        "id": id,
        "urn": format!("soundcloud:tracks:{id}"),
        "title": title,
        "duration": 180_000,
        "playback_count": 1000,
        "likes_count": 50,
        "user": {
            "id": id + 100,
            "urn": format!("soundcloud:users:{}", id + 100),
            "username": format!("Artist {id}"),
        }
    })
}

struct PlaylistServerState {
    tracks: Vec<u64>,
    removed: Vec<String>,
    fail_remove: bool,
}

fn answer(state: &Arc<Mutex<PlaylistServerState>>, hit: &Hit) -> Reply {
    let path = hit.path.split('?').next().unwrap_or("");
    if hit.method == "POST" && path == "/playlists/soundcloud%3Aplaylists%3A501/tracks" {
        let mut s = state.lock().unwrap();
        if s.fail_remove {
            return Reply::json(409, r#"{"error":"playlist_revision_conflict"}"#);
        }
        if let Ok(v) = serde_json::from_str::<Value>(&hit.body)
            && let Some(urn) = v.get("remove").and_then(Value::as_str)
        {
            s.removed.push(urn.to_owned());
            if let Some(id) = urn.rsplit(':').next().and_then(|n| n.parse::<u64>().ok()) {
                s.tracks.retain(|&t| t != id);
            }
        }
        return Reply::json(200, "{}");
    }
    let body = match path {
        "/me" => return Reply::json(200, common::USER),
        "/me/subscription" => json!({ "premium": true }),
        "/me/playlists" | "/users/soundcloud%3Ausers%3A7/playlists" => json!({
            "collection": [{
                "id": 501,
                "urn": PLAYLIST_URN,
                "title": "My Set",
                "track_count": state.lock().unwrap().tracks.len(),
                "sharing": "public",
                "user": { "id": 7, "urn": "soundcloud:users:7", "username": "fixture" }
            }],
            "has_more": false
        }),
        "/playlists/soundcloud%3Aplaylists%3A501/tracks" => {
            let items: Vec<Value> = state
                .lock()
                .unwrap()
                .tracks
                .iter()
                .map(|&id| track(id, &format!("Track {id}")))
                .collect();
            json!({ "collection": items, "has_more": false })
        }
        _ => json!({ "collection": [], "has_more": false }),
    };
    Reply::json(200, &body.to_string())
}

async fn start_playlist_host(
    fail_remove: bool,
) -> (
    Server,
    Arc<Mutex<PlaylistServerState>>,
    common::Fixture,
    String,
    String,
) {
    let state = Arc::new(Mutex::new(PlaylistServerState {
        tracks: vec![101, 102],
        removed: Vec::new(),
        fail_remove,
    }));
    let srv_state = Arc::clone(&state);
    let api = Server::start(move |hit| answer(&srv_state, hit)).await;
    let closed = Server::closed().await;
    let api_base = api.base.clone();
    let fixture = common::start_custom(common::legacy_files, move |setup| {
        setup.api = endpoints(&api_base, &api_base, &closed);
        setup.bases = common::bases(&api_base);
    })
    .await;
    let cookie = fixture.login().await;
    eventually("auth validated", || {
        let store = fixture.host.app().store().clone();
        async move {
            store
                .get(sc_auth::SLICE_KEY)
                .is_some_and(|s| s.value["validated"] == true)
        }
    })
    .await;

    let lib = fixture.host.app().state::<Library>();
    let mine_key = lib.open(ListKey::MyPlaylists);
    let list_key = lib.open(ListKey::PlaylistTracks {
        urn: PLAYLIST_URN.to_owned(),
    });
    eventually("owned playlist loaded", || {
        let store = fixture.host.app().store().clone();
        let mine_key = mine_key.clone();
        async move {
            store.get(&mine_key).is_some_and(|s| {
                s.value["items"]
                    .as_array()
                    .is_some_and(|arr| arr.iter().any(|v| v == PLAYLIST_URN))
            })
        }
    })
    .await;
    eventually("playlist tracks loaded", || {
        let store = fixture.host.app().store().clone();
        let list_key = list_key.clone();
        async move {
            store.get(&list_key).is_some_and(|s| {
                s.value["fetching"] == false && s.value["items"].as_array().map(Vec::len) == Some(2)
            })
        }
    })
    .await;

    (api, state, fixture, cookie, list_key)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn context_menu_remove_from_playlist_removes_track_from_library() {
    let (_api, state, fixture, cookie, list_key) = start_playlist_host(false).await;
    fixture
        .rpc(
            &cookie,
            "ui.menu_open_track",
            json!({
                "urn": TRACK_1,
                "surface": "collection",
                "x": 120.0,
                "y": 140.0,
                "playlist_urn": PLAYLIST_URN
            }),
        )
        .await;
    let menu = fixture
        .host
        .app()
        .store()
        .get(UI_CONTEXT_MENU_KEY)
        .expect("context menu slice");
    let has_remove = menu.value["groups"]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|g| g["items"].as_array().into_iter().flatten())
        .any(|item| item["id"] == "remove_from_playlist");
    assert!(has_remove, "menu must include remove_from_playlist");

    fixture
        .rpc(
            &cookie,
            "ui.menu_run",
            json!({ "id": "remove_from_playlist" }),
        )
        .await;

    eventually("track removed from playlist slice", || {
        let store = fixture.host.app().store().clone();
        let list_key = list_key.clone();
        async move {
            store.get(&list_key).is_some_and(|s| {
                s.value["items"]
                    .as_array()
                    .is_some_and(|items| items == &[json!(TRACK_2)])
            })
        }
    })
    .await;
    assert_eq!(state.lock().unwrap().removed, vec![TRACK_1.to_owned()]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn context_menu_remove_from_playlist_shows_toast_on_failure() {
    let (_api, _state, fixture, cookie, list_key) = start_playlist_host(true).await;
    fixture
        .rpc(
            &cookie,
            "ui.menu_open_track",
            json!({
                "urn": TRACK_1,
                "surface": "collection",
                "x": 120.0,
                "y": 140.0,
                "playlist_urn": PLAYLIST_URN
            }),
        )
        .await;
    fixture
        .rpc(
            &cookie,
            "ui.menu_run",
            json!({ "id": "remove_from_playlist" }),
        )
        .await;

    eventually("typed error toast emitted", || {
        let store = fixture.host.app().store().clone();
        async move {
            store.get(UI_TOASTS_KEY).is_some_and(|s| {
                s.value.as_array().is_some_and(|items| {
                    items
                        .iter()
                        .any(|t| t["tone"] == "bad" && t["key"] == "playlist.remove_failed")
                })
            })
        }
    })
    .await;
    let slice = fixture.host.app().store().get(&list_key).unwrap();
    assert_eq!(slice.value["items"], json!([TRACK_1, TRACK_2]));
}

#[cfg(any(windows, target_os = "linux"))]
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn appearance_software_rendering_toggle_writes_file_and_updates_slice() {
    let fixture = common::start().await;
    let cookie = fixture.login().await;
    let flag_path = fixture.dir.path().join("render_mode.json");

    let ok = fixture
        .rpc(
            &cookie,
            "ui.appearance_render_mode_set",
            json!({ "software": true }),
        )
        .await;
    assert_eq!(ok, json!(true));
    assert!(flag_path.exists(), "render_mode.json must be written");
    let raw: Value = serde_json::from_slice(&std::fs::read(&flag_path).unwrap()).unwrap();
    assert_eq!(raw, json!({ "software_rendering": true }));

    let state = fixture
        .host
        .app()
        .store()
        .get(scd_boot::RENDER_MODE_KEY)
        .expect("render_mode.state slice");
    assert_eq!(state.value["supported"], true);
    assert_eq!(state.value["software_rendering"], true);
    assert_eq!(state.value["restart_required"], true);

    let off = fixture
        .rpc(
            &cookie,
            "ui.appearance_render_mode_set",
            json!({ "software": false }),
        )
        .await;
    assert_eq!(off, json!(true));
    let raw: Value = serde_json::from_slice(&std::fs::read(&flag_path).unwrap()).unwrap();
    assert_eq!(raw, json!({ "software_rendering": false }));
    let state = fixture
        .host
        .app()
        .store()
        .get(scd_boot::RENDER_MODE_KEY)
        .unwrap();
    assert_eq!(state.value["software_rendering"], false);
    assert_eq!(state.value["restart_required"], false);
}
