use crate::common;
use crate::offline_support;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use common::{eventually, next_slice, slice, subscribe};
use offline_support::{playlist_meta, sample_track, write_audio};
use sc_app::Change;
use sc_cache::Cache;
use serde_json::json;

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn offline_slices_collections_search_sort_play_and_clear_cache() {
    let fixture = common::start().await;
    let cookie = fixture.login().await;
    let cache = fixture.host.app().state::<Cache>().clone();
    let audio_dir = fixture.dir.path().join("cache").join("audio");
    let liked_dir = fixture.dir.path().join("cache").join("audio_liked");

    let t1 = sample_track(101, "Alpha Horizon", "Nova", 240_000);
    let t2 = sample_track(102, "Beta Echo", "Kestrel", 180_000);
    let t3 = sample_track(103, "Gamma Drift", "Vesper", 300_000);
    let t4 = sample_track(104, "Delta Mist", "Orin", 150_000);
    write_audio(&liked_dir, 101, 16_384);
    write_audio(&audio_dir, 102, 32_768);
    write_audio(&liked_dir, 103, 8_192);

    cache.offline_remember_liked(vec![t1.clone(), t4.clone()], true, false);
    cache.offline_remember_tracks(vec![t2.clone(), t3.clone()]);
    cache.offline_remember_collection(
        "playlist:p1",
        playlist_meta("Night Mix", "DJ Dusk"),
        vec![t1.clone(), t3.clone()],
    );
    cache.refresh_saved();

    let mut socket = fixture.socket(&cookie).await;
    subscribe(
        &mut socket,
        &[
            "ui.offline_head",
            "ui.offline_forge",
            "ui.offline_storage",
            "ui.offline_toolbar",
            "ui.offline_collections",
            "ui.offline_list",
            "offline_track:",
            "player.now",
        ],
    )
    .await;
    fixture
        .rpc(&cookie, "ui.offline_mount", json!({ "active": true }))
        .await;
    let head = next_slice(&mut socket, "ui.offline_head").await;
    assert_eq!(
        (
            head["loading"].as_bool(),
            head["cached_count"].as_u64(),
            head["liked_cached_count"].as_u64(),
            head["total_bytes"].as_u64()
        ),
        (Some(false), Some(3), Some(1), Some(16_384 + 32_768 + 8_192))
    );
    assert_eq!(next_slice(&mut socket, "ui.offline_list").await["total"], 2);

    let mut snap_sock = fixture.socket(&cookie).await;
    let snap = subscribe(
        &mut snap_sock,
        &[
            "ui.offline_toolbar",
            "ui.offline_storage",
            "ui.offline_collections",
            "ui.offline_list",
            "offline_track:",
        ],
    )
    .await;
    let tb = slice(&snap, "ui.offline_toolbar");
    assert_eq!(
        (
            tb["section"].as_str(),
            tb["likes_count"].as_u64(),
            tb["downloaded_count"].as_u64(),
            tb["cached_count"].as_u64(),
            tb["playlists_count"].as_u64(),
            tb["playable_count"].as_u64()
        ),
        (Some("likes"), Some(2), Some(2), Some(3), Some(1), Some(1))
    );
    let st = slice(&snap, "ui.offline_storage");
    assert_eq!(
        (
            st["liked_bytes"].as_u64(),
            st["cache_bytes"].as_u64(),
            st["liked_count"].as_u64(),
            st["liked_cached_count"].as_u64()
        ),
        (Some(16_384 + 8_192), Some(32_768), Some(2), Some(1))
    );

    fixture
        .rpc(
            &cookie,
            "ui.offline_open_collection",
            json!({ "scope": "playlist:p1" }),
        )
        .await;
    let list = next_slice(&mut socket, "ui.offline_list").await;
    assert_eq!(list["open_scope"], "playlist:p1");
    assert_eq!(
        list["items"],
        json!(["soundcloud:tracks:101", "soundcloud:tracks:103"])
    );

    fixture
        .rpc(
            &cookie,
            "ui.offline_set_section",
            json!({ "section": "downloaded" }),
        )
        .await;
    let downloaded = next_slice(&mut socket, "ui.offline_list").await;
    let mut downloaded_urns: Vec<String> = downloaded["items"]
        .as_array()
        .expect("downloaded items")
        .iter()
        .filter_map(|value| value.as_str().map(ToOwned::to_owned))
        .collect();
    downloaded_urns.sort();
    assert_eq!(
        downloaded_urns,
        vec![
            "soundcloud:tracks:101".to_owned(),
            "soundcloud:tracks:103".to_owned()
        ]
    );
    assert_eq!(downloaded["total"], 2);

    fixture
        .rpc(
            &cookie,
            "ui.offline_set_section",
            json!({ "section": "cached" }),
        )
        .await;
    assert_eq!(next_slice(&mut socket, "ui.offline_list").await["total"], 3);

    fixture
        .rpc(&cookie, "ui.offline_set_sort", json!({ "sort": "size" }))
        .await;
    assert_eq!(
        next_slice(&mut socket, "ui.offline_list").await["items"],
        json!([
            "soundcloud:tracks:102",
            "soundcloud:tracks:101",
            "soundcloud:tracks:103"
        ])
    );

    fixture
        .rpc(&cookie, "ui.offline_set_query", json!({ "query": "gamma" }))
        .await;
    assert_eq!(
        next_slice(&mut socket, "ui.offline_list").await["items"],
        json!(["soundcloud:tracks:103"])
    );

    fixture
        .rpc(&cookie, "ui.offline_set_query", json!({ "query": "" }))
        .await;
    let _ = next_slice(&mut socket, "ui.offline_list").await;

    fixture
        .rpc(
            &cookie,
            "ui.offline_play",
            json!({ "urn": "soundcloud:tracks:101", "shuffle": false }),
        )
        .await;
    assert_eq!(
        next_slice(&mut socket, "player.now").await["track"],
        "soundcloud:tracks:101"
    );

    fixture
        .rpc(&cookie, "ui.offline_clear_cache", json!({ "liked": false }))
        .await;
    loop {
        let s = next_slice(&mut socket, "ui.offline_storage").await;
        if s["clearing"] == false && s["cache_bytes"] == 0 {
            assert_eq!(s["file_count"], 2);
            break;
        }
    }

    let removed = fixture
        .rpc(
            &cookie,
            "ui.offline_remove_collection",
            json!({ "scope": "playlist:p1" }),
        )
        .await;
    assert_eq!(removed, json!(1));
    assert!(cache.is_cached("soundcloud:tracks:101"));
    assert!(!cache.is_cached("soundcloud:tracks:103"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn hidden_drawing_skips_offline_publishes_and_recovers_once_on_show() {
    let fixture = common::start().await;
    let cookie = fixture.login().await;
    let app = fixture.host.app().clone();
    let cache = app.state::<Cache>().clone();
    let liked_dir = fixture.dir.path().join("cache").join("audio_liked");

    let t1 = sample_track(201, "Alpha One", "Nova", 210_000);
    let t2 = sample_track(202, "Beta Two", "Kestrel", 190_000);
    write_audio(&liked_dir, 201, 16_384);
    cache.offline_remember_liked(vec![t1.clone()], true, false);
    cache.refresh_saved();

    fixture
        .rpc(&cookie, "ui.offline_mount", json!({ "active": true }))
        .await;
    eventually("initial offline head ready", || {
        let app = app.clone();
        async move {
            app.store()
                .get("ui.offline_head")
                .is_some_and(|s| s.value["loading"] == false && s.value["cached_count"] == 1)
        }
    })
    .await;

    app.set_surface("main", false);
    eventually("drawing off", || {
        let app = app.clone();
        async move { !app.drawing() }
    })
    .await;
    tokio::time::sleep(Duration::from_millis(60)).await;

    let counts: Arc<Mutex<HashMap<String, usize>>> = Arc::new(Mutex::new(HashMap::new()));
    let counter_map = counts.clone();
    let mut rx = app.store().bus().subscribe();
    let counter = tokio::spawn(async move {
        while let Ok(change) = rx.recv().await {
            if let Change::Slice(s) = change
                && (s.key.starts_with("ui.offline_") || s.key.starts_with("offline_track:"))
            {
                *counter_map
                    .lock()
                    .unwrap()
                    .entry(s.key.to_string())
                    .or_default() += 1;
            }
        }
    });

    write_audio(&liked_dir, 202, 24_576);
    cache.offline_remember_liked(vec![t1.clone(), t2.clone()], true, false);
    cache.offline_remember_collection(
        "playlist:p2",
        playlist_meta("Hidden Set", "DJ Quiet"),
        vec![t1, t2],
    );
    cache.refresh_saved();
    tokio::time::sleep(Duration::from_millis(150)).await;
    assert!(counts.lock().unwrap().is_empty());

    app.set_surface("main", true);
    eventually("offline head recovered on show", || {
        let app = app.clone();
        async move {
            app.store()
                .get("ui.offline_head")
                .is_some_and(|s| s.value["cached_count"] == 2)
        }
    })
    .await;
    tokio::time::sleep(Duration::from_millis(80)).await;
    counter.abort();

    let got = counts.lock().unwrap();
    for key in [
        "ui.offline_head",
        "ui.offline_forge",
        "ui.offline_storage",
        "ui.offline_toolbar",
        "ui.offline_collections",
        "ui.offline_list",
        "offline_track:soundcloud:tracks:202",
    ] {
        assert_eq!(got.get(key).copied(), Some(1), "{key}: {got:?}");
    }
    assert_eq!(
        got.get("offline_track:soundcloud:tracks:201").copied(),
        None
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn like_auto_downloads_only_new_likes_and_toggle_saves_a_track() {
    let fixture = common::start().await;
    let cookie = fixture.login().await;
    let app = fixture.host.app().clone();
    let cache = app.state::<Cache>().clone();

    let t1 = sample_track(401, "Already Liked", "Nova", 180_000);
    let t2 = sample_track(402, "Fresh Like", "Nova", 180_000);
    let already = t1.urn.clone();
    let fresh = t2.urn.clone();
    cache.offline_remember_tracks(vec![t1, t2]);

    let liked = fixture
        .rpc(
            &cookie,
            "ui.like_track",
            json!({ "urn": already, "on": true }),
        )
        .await;
    assert_eq!(liked, json!(true));
    assert!(!cache.is_pinned(&already));

    fixture
        .rpc(
            &cookie,
            "settings.desktop_patch",
            json!({ "auto_download_likes": true }),
        )
        .await;
    tokio::time::sleep(Duration::from_millis(120)).await;
    assert!(
        !cache.is_pinned(&already),
        "turning the setting on must not download existing likes"
    );

    let liked = fixture
        .rpc(
            &cookie,
            "ui.like_track",
            json!({ "urn": fresh, "on": true }),
        )
        .await;
    assert_eq!(liked, json!(true));
    common::eventually("fresh like downloaded in background", || {
        let app = app.clone();
        let fresh = fresh.clone();
        async move {
            app.store().get(sc_cache::SAVED_KEY).is_some_and(|slice| {
                slice.value["urns"]
                    .as_array()
                    .is_some_and(|urns| urns.iter().any(|urn| urn == fresh.as_str()))
            })
        }
    })
    .await;
    assert!(cache.is_pinned(&fresh));
    assert!(!cache.is_pinned(&already));

    let removed = fixture
        .rpc(&cookie, "ui.offline_toggle_track", json!({ "urn": fresh }))
        .await;
    assert_eq!(removed, json!(false));
    assert!(!cache.is_pinned(&fresh));

    let saved = fixture
        .rpc(&cookie, "ui.offline_toggle_track", json!({ "urn": fresh }))
        .await;
    assert_eq!(saved, json!(true));
    assert!(cache.is_pinned(&fresh));
}
