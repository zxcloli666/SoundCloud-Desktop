use crate::common;

use std::sync::{Arc, Mutex};

use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use common::eventually;
use sc_api::testing::{Hit, Reply, Server, endpoints};
use sc_cache::Cache;
use scd_host::{UI_PLAYLIST_HERO_KEY, UI_PLAYLIST_SAVE_KEY, UI_PLAYLIST_TRACKS_KEY};
use serde_json::{Value, json};

const PL_URN: &str = "soundcloud:playlists:601";

#[derive(Default)]
struct PlaylistApiState {
    artwork_url: Option<String>,
    cover_puts: Vec<String>,
    deleted: bool,
}

fn track(id: u64, title: &str, artist: &str) -> Value {
    json!({
        "id": id,
        "urn": format!("soundcloud:tracks:{id}"),
        "title": title,
        "duration": 200_000,
        "playback_count": 500 + id,
        "likes_count": 20 + id,
        "artwork_url": format!("https://i1.sndcdn.com/artworks-{id}-large.jpg"),
        "user": {
            "id": id + 100,
            "urn": format!("soundcloud:users:{}", id + 100),
            "username": artist
        }
    })
}

fn handler(state: &Arc<Mutex<PlaylistApiState>>, hit: &Hit) -> Reply {
    let path = hit.path.split('?').next().unwrap_or(&hit.path);
    match (hit.method.as_str(), path) {
        ("GET", "/me") => Reply::json(200, common::USER),
        ("GET", "/me/subscription") => Reply::json(200, r#"{"premium":true}"#),
        ("GET", "/playlists/soundcloud%3Aplaylists%3A601") => {
            let art = state.lock().unwrap().artwork_url.clone();
            Reply::json(
                200,
                &json!({
                    "id": 601,
                    "urn": PL_URN,
                    "title": "Crate Alpha",
                    "sharing": "public",
                    "artwork_url": art,
                    "track_count": 2,
                    "duration": 400_000,
                    "user": { "id": 7, "urn": "soundcloud:users:7", "username": "fixture" }
                })
                .to_string(),
            )
        }
        ("GET", "/playlists/soundcloud%3Aplaylists%3A601/tracks") => Reply::json(
            200,
            &json!({
                "collection": [
                    track(701, "Midnight Runner", "Kavinsky"),
                    track(702, "Velvet Rain", "Lorn"),
                ],
                "has_more": false
            })
            .to_string(),
        ),
        ("PUT", "/playlists/soundcloud%3Aplaylists%3A601/artwork") => {
            let mut st = state.lock().unwrap();
            st.cover_puts.push(hit.body.clone());
            st.artwork_url = Some("https://i1.sndcdn.com/artworks-updated601-large.png".into());
            Reply::json(200, "{}")
        }
        ("DELETE", "/playlists/soundcloud%3Aplaylists%3A601") => {
            state.lock().unwrap().deleted = true;
            Reply::json(200, "{}")
        }
        ("GET", p) if p.starts_with("/tracks/") && p.ends_with("/stream") => common::answer(hit),
        ("GET", "/audio/1") => common::answer(hit),
        _ => Reply::json(200, "{}"),
    }
}

async fn wait_slice(
    fixture: &common::Fixture,
    label: &str,
    key: &'static str,
    pred: impl Fn(&Value) -> bool + Copy,
) -> Value {
    eventually(label, || {
        let store = fixture.host.app().store().clone();
        async move { store.get(key).is_some_and(|v| pred(&v.value)) }
    })
    .await;
    (*fixture.host.app().store().get(key).unwrap().value).clone()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn playlist_filter_offline_save_cover_editor_and_delete() {
    let state = Arc::new(Mutex::new(PlaylistApiState::default()));
    let api_state = Arc::clone(&state);
    let api = Server::start(move |hit| handler(&api_state, hit)).await;
    let closed = Server::closed().await;
    let api_base = api.base.clone();
    let fixture = common::start_custom(common::legacy_files, move |setup| {
        setup.api = endpoints(&api_base, &api_base, &closed);
        setup.bases = common::bases(&api_base);
    })
    .await;
    let cookie = fixture.login().await;
    wait_slice(&fixture, "auth validated", sc_auth::SLICE_KEY, |v| {
        v["validated"] == true
    })
    .await;

    fixture
        .rpc(&cookie, "ui.playlist_mount", json!({ "urn": PL_URN }))
        .await;
    wait_slice(
        &fixture,
        "playlist tracks loaded",
        UI_PLAYLIST_TRACKS_KEY,
        |v| v["tracks"].as_array().is_some_and(|a| a.len() == 2),
    )
    .await;

    fixture
        .rpc(
            &cookie,
            "ui.playlist_set_query",
            json!({ "query": "velvet" }),
        )
        .await;
    let filtered = wait_slice(
        &fixture,
        "sequence list filtered",
        UI_PLAYLIST_TRACKS_KEY,
        |v| {
            v["query"] == "velvet"
                && v["tracks"]
                    .as_array()
                    .is_some_and(|a| a.len() == 1 && a[0]["urn"] == "soundcloud:tracks:702")
        },
    )
    .await;
    assert_eq!(filtered["tracks"][0]["title"], "Velvet Rain");

    fixture
        .rpc(&cookie, "ui.playlist_set_query", json!({ "query": "" }))
        .await;
    wait_slice(&fixture, "filter cleared", UI_PLAYLIST_TRACKS_KEY, |v| {
        v["tracks"].as_array().is_some_and(|a| a.len() == 2)
    })
    .await;

    assert_eq!(
        fixture
            .host
            .app()
            .store()
            .get(UI_PLAYLIST_HERO_KEY)
            .unwrap()
            .value["offline_copy"],
        false
    );
    let queued = fixture
        .rpc(&cookie, "ui.playlist_save_cache", json!(null))
        .await;
    assert_eq!(queued, json!(2));
    wait_slice(
        &fixture,
        "playlist offline save complete",
        UI_PLAYLIST_SAVE_KEY,
        |v| v["total"] == 2 && v["saved"] == 2 && v["caching"] == false,
    )
    .await;
    wait_slice(
        &fixture,
        "playlist hero offlineCopy link active",
        UI_PLAYLIST_HERO_KEY,
        |v| v["offline_copy"] == true,
    )
    .await;
    let cache = fixture.host.app().state::<Cache>();
    assert!(cache.is_cached("soundcloud:tracks:701"));
    assert!(cache.is_cached("soundcloud:tracks:702"));
    assert!(cache.is_pinned("soundcloud:tracks:701"));
    assert!(cache.is_pinned("soundcloud:tracks:702"));

    let data_url = format!(
        "data:image/png;base64,{}",
        BASE64.encode(common::media_files::minimal_png())
    );
    fixture
        .rpc(
            &cookie,
            "library.cover_send",
            json!({ "playlist": PL_URN, "image": data_url }),
        )
        .await;
    assert_eq!(state.lock().unwrap().cover_puts.len(), 1);
    wait_slice(
        &fixture,
        "cover change reported on hero",
        UI_PLAYLIST_HERO_KEY,
        |v| v["cover_change"]["phase"] == "syncing",
    )
    .await;
    fixture
        .rpc(&cookie, "library.cover_drop", json!({ "urn": PL_URN }))
        .await;
    wait_slice(
        &fixture,
        "cover change cleared after drop",
        UI_PLAYLIST_HERO_KEY,
        |v| v["cover_change"].is_null(),
    )
    .await;

    fixture
        .rpc(&cookie, "ui.playlist_delete", json!(null))
        .await;
    assert!(state.lock().unwrap().deleted);
    drop(api);
}
