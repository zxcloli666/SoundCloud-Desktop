use crate::common;
use crate::offline_support;

use std::time::Duration;

use common::eventually;
use offline_support::{playlist_meta, sample_track, write_audio};
use sc_api::testing::{Hit, Reply, Server, endpoints};
use sc_cache::Cache;
use sc_library::{ListKey, SearchSource, StripKind};
use scd_host::{UI_CONTEXT_MENU_KEY, UI_SELECTION_KEY};
use serde_json::{Value, json};

fn playlist_api_answer(hit: &Hit) -> Reply {
    let path = hit.path.split('?').next().unwrap_or("");
    if path == "/search/users" {
        return Reply::json(
            200,
            &json!({
                "collection": [{
                    "id": 77,
                    "urn": "soundcloud:users:77",
                    "username": "Mila"
                }]
            })
            .to_string(),
        );
    }
    if path == "/me/followings" {
        return Reply::json(200, r#"{"collection":[]}"#);
    }
    if path == "/me/playlists" {
        return Reply::json(
            200,
            &json!({
                "collection": [{
                    "id": 501,
                    "urn": "soundcloud:playlists:501",
                    "title": "Night Drive",
                    "track_count": 1,
                    "user": { "id": 7, "urn": "soundcloud:users:7", "username": "loli" },
                    "tracks": [{
                        "id": 101,
                        "urn": "soundcloud:tracks:101",
                        "title": "Nightcall",
                        "duration": 240_000,
                        "user": { "id": 11, "urn": "soundcloud:users:11", "username": "Kavinsky" }
                    }]
                }]
            })
            .to_string(),
        );
    }
    if path == "/playlists/soundcloud%3Aplaylists%3A501/tracks"
        || path == "/playlists/soundcloud:playlists:501/tracks"
    {
        return Reply::json(
            200,
            &json!({
                "collection": [{
                    "id": 101,
                    "urn": "soundcloud:tracks:101",
                    "title": "Nightcall",
                    "duration": 240_000,
                    "user": { "id": 11, "urn": "soundcloud:users:11", "username": "Kavinsky" }
                }]
            })
            .to_string(),
        );
    }
    common::answer(hit)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn offline_unmount_clears_track_slices_and_remount_restores() {
    let fixture = common::start().await;
    let cookie = fixture.login().await;
    let app = fixture.host.app().clone();
    let cache = app.state::<Cache>().clone();
    let liked_dir = fixture.dir.path().join("cache").join("audio_liked");

    let t1 = sample_track(301, "First Light", "Nova", 200_000);
    let t2 = sample_track(302, "Second Echo", "Vesper", 180_000);
    write_audio(&liked_dir, 301, 16_384);
    write_audio(&liked_dir, 302, 16_384);
    cache.offline_remember_liked(vec![t1.clone(), t2.clone()], true, false);
    cache.offline_remember_collection("playlist:m1", playlist_meta("Set", "DJ"), vec![t1, t2]);
    cache.refresh_saved();

    fixture
        .rpc(&cookie, "ui.offline_mount", json!({ "active": true }))
        .await;
    let store = app.store().clone();
    eventually("offline track slices published", || {
        let store = store.clone();
        async move {
            store.get("offline_track:soundcloud:tracks:301").is_some()
                && store.get("offline_track:soundcloud:tracks:302").is_some()
        }
    })
    .await;

    fixture
        .rpc(&cookie, "ui.offline_mount", json!({ "active": false }))
        .await;
    assert!(store.get("offline_track:soundcloud:tracks:301").is_none());
    assert!(store.get("offline_track:soundcloud:tracks:302").is_none());
    let list = store.get("ui.offline_list").unwrap().value;
    assert_eq!(list["total"], 0);
    assert_eq!(list["items"], json!([]));

    fixture
        .rpc(&cookie, "ui.offline_mount", json!({ "active": true }))
        .await;
    eventually("offline track slices restored on remount", || {
        let store = store.clone();
        async move {
            store.get("offline_track:soundcloud:tracks:301").is_some()
                && store
                    .get("ui.offline_list")
                    .is_some_and(|s| s.value["total"] == 2)
        }
    })
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn selection_clear_and_switch_remove_family_slices() {
    let fixture = common::start().await;
    let cookie = fixture.login().await;
    let store = fixture.host.app().store().clone();

    fixture
        .rpc(
            &cookie,
            "ui.selection_click",
            json!({
                "key": "ui_selection:library:likes",
                "urn": "soundcloud:tracks:1",
                "mode": "toggle"
            }),
        )
        .await;
    assert!(store.get("ui_selection:library:likes").is_some());

    fixture
        .rpc(
            &cookie,
            "ui.selection_click",
            json!({
                "key": "ui_selection:library:history",
                "urn": "soundcloud:tracks:2",
                "mode": "toggle"
            }),
        )
        .await;
    assert!(store.get("ui_selection:library:likes").is_none());
    assert!(store.get("ui_selection:library:history").is_some());

    fixture
        .rpc(
            &cookie,
            "ui.selection_click",
            json!({
                "key": "ui_selection:library:history",
                "urn": "soundcloud:tracks:2",
                "mode": "toggle"
            }),
        )
        .await;
    assert!(store.get("ui_selection:library:history").is_none());

    fixture
        .rpc(
            &cookie,
            "ui.selection_click",
            json!({
                "key": "ui_selection:playlist:p1",
                "urn": "soundcloud:tracks:3",
                "mode": "toggle"
            }),
        )
        .await;
    assert!(store.get("ui_selection:playlist:p1").is_some());
    fixture
        .rpc(&cookie, "ui.selection_clear", Value::Null)
        .await;
    assert!(store.get("ui_selection:playlist:p1").is_none());
    assert_eq!(store.get(UI_SELECTION_KEY).unwrap().value["count"], 0);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn chat_people_and_playlist_menu_release_library_watchers() {
    let api = Server::start(playlist_api_answer).await;
    let base = api.base.clone();
    let fixture = common::start_custom(common::legacy_files, move |setup| {
        setup.api = endpoints(&base, &base, &base);
        setup.bases = common::bases(&base);
        setup.library_timing.gc = Duration::from_millis(80);
        setup.library_timing.sweep = Duration::from_millis(40);
    })
    .await;
    let cookie = fixture.login().await;
    let store = fixture.host.app().store().clone();
    eventually("auth validated", || {
        let store = store.clone();
        async move {
            store
                .get(sc_auth::SLICE_KEY)
                .is_some_and(|s| s.value["validated"] == true)
        }
    })
    .await;

    fixture.rpc(&cookie, "ui.chat_open_new", Value::Null).await;
    fixture
        .rpc(&cookie, "ui.chat_people_query", json!({ "query": "mila" }))
        .await;
    let q1 = ListKey::SearchStrip {
        source: SearchSource::Soundcloud,
        kind: StripKind::Users,
        q: "mila".into(),
    }
    .family_key();
    let q2 = ListKey::SearchStrip {
        source: SearchSource::Soundcloud,
        kind: StripKind::Users,
        q: "nova".into(),
    }
    .family_key();
    eventually("first chat search list populated", || {
        let store = store.clone();
        let key = q1.clone();
        async move { store.get(&key).is_some() }
    })
    .await;

    fixture
        .rpc(&cookie, "ui.chat_people_query", json!({ "query": "nova" }))
        .await;
    eventually("previous chat search list swept after query change", || {
        let store = store.clone();
        let key = q1.clone();
        async move { store.get(&key).is_none() }
    })
    .await;

    fixture.rpc(&cookie, "ui.chat_close_new", Value::Null).await;
    eventually("active chat search list swept after modal close", || {
        let store = store.clone();
        let key = q2.clone();
        async move { store.get(&key).is_none() }
    })
    .await;

    fixture
        .rpc(
            &cookie,
            "library.open",
            json!({ "key": { "list": "my_playlists" } }),
        )
        .await;
    eventually("playlist slice loaded", || {
        let store = store.clone();
        async move { store.get("playlist:soundcloud:playlists:501").is_some() }
    })
    .await;
    fixture
        .rpc(
            &cookie,
            "ui.menu_open_playlist",
            json!({ "urn": "soundcloud:playlists:501", "x": 80.0, "y": 80.0 }),
        )
        .await;
    eventually("playlist menu open", || {
        let store = store.clone();
        async move {
            store
                .get(UI_CONTEXT_MENU_KEY)
                .is_some_and(|s| !s.value.is_null())
        }
    })
    .await;
    fixture
        .rpc(&cookie, "ui.menu_run", json!({ "id": "pl_save_offline" }))
        .await;
    let pl_tracks = ListKey::PlaylistTracks {
        urn: "soundcloud:playlists:501".into(),
    }
    .family_key();
    eventually("playlist tracks list swept after pl_save_offline", || {
        let store = store.clone();
        let key = pl_tracks.clone();
        async move { store.get(&key).is_none() }
    })
    .await;
    drop(api);
}
