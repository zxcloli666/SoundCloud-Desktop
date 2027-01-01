use crate::common;

use common::eventually;
use sc_api::testing::{Hit, Reply, Server, endpoints};
use sc_cache::Cache;
use scd_host::{
    UI_ALBUM_CAST_KEY, UI_ALBUM_HERO_KEY, UI_ALBUM_LIKE_KEY, UI_ALBUM_PLAY_KEY, UI_ALBUM_SAVE_KEY,
    UI_ALBUM_TRACKS_KEY,
};
use serde_json::{Value, json};

fn album_track(id: u64, title: &str, wanted: bool) -> Value {
    let mut v = json!({
        "id": id,
        "urn": format!("soundcloud:tracks:{id}"),
        "title": title,
        "duration": 220_000,
        "playback_count": 9000 + id,
        "likes_count": 400 + id,
        "artwork_url": format!("https://i1.sndcdn.com/artworks-{id}-large.jpg"),
        "user": {
            "id": 11,
            "urn": "soundcloud:users:11",
            "username": "Kavinsky"
        }
    });
    if wanted {
        v["enrichment"] = json!({ "availability": "wanted" });
    }
    v
}

fn album_answer(hit: &Hit) -> Reply {
    let path = hit.path.split('?').next().unwrap_or(&hit.path);
    let body = match (hit.method.as_str(), path) {
        ("GET", "/me") => return Reply::json(200, common::USER),
        ("GET", "/me/subscription") => json!({ "premium": true }),
        ("GET", "/albums/alb-outrun") => json!({
            "id": "alb-outrun",
            "title": "OutRun",
            "type": "album",
            "release_year": 2013,
            "cover_url": "https://i1.sndcdn.com/artworks-nightcall-t200x200.png",
            "confidence": 0.94,
            "sc_playlist_urn": "soundcloud:playlists:777",
            "primary_artist": {
                "id": "art-11",
                "name": "Kavinsky",
                "role": "primary",
                "avatar_url": "https://i1.sndcdn.com/artworks-nightcall-t200x200.png"
            },
            "artists": [
                { "id": "art-11", "name": "Kavinsky", "role": "primary" },
                { "id": "art-12", "name": "Lovefoxxx", "role": "featured" },
                { "id": "art-13", "name": "Guy-Manuel", "role": "producer" }
            ],
            "tracks": [
                album_track(201, "Prelude", false),
                album_track(202, "Nightcall", false),
                album_track(203, "Unreleased Cut", true)
            ]
        }),
        ("GET", "/artists/art-11/star") => json!({
            "premium": true,
            "aura_id": "magma"
        }),
        ("GET", "/likes/playlists/soundcloud%3Aplaylists%3A777") => json!({ "liked": false }),
        ("POST", "/likes/playlists/soundcloud%3Aplaylists%3A777")
        | ("DELETE", "/likes/playlists/soundcloud%3Aplaylists%3A777") => json!({}),
        ("GET", p) if p.starts_with("/tracks/") && p.ends_with("/stream") => {
            return common::answer(hit);
        }
        ("GET", "/audio/1") => return common::answer(hit),
        _ => json!({}),
    };
    Reply::json(200, &body.to_string())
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
async fn album_page_slices_star_cast_wanted_and_play() {
    let api = Server::start(album_answer).await;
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
    let app = fixture.host.app();

    fixture
        .rpc(&cookie, "ui.album_mount", json!({ "id": "alb-outrun" }))
        .await;

    let hero = wait_slice(
        &fixture,
        "album hero and star loaded",
        UI_ALBUM_HERO_KEY,
        |v| v["loaded"] == true && v["has_star"] == true,
    )
    .await;

    assert_eq!(hero["title"], "OutRun");
    assert_eq!(hero["verified"], true);
    assert_eq!(hero["aura"]["id"], "magma");
    assert_eq!(hero["aura"]["primary"], "#ff5500");
    assert_eq!(hero["aura"]["ring_stops"].as_array().unwrap().len(), 4);
    assert_eq!(hero["track_count"], 3);
    assert_eq!(hero["available_count"], 2);
    assert_eq!(hero["total_duration_ms"], 440_000);

    let cast = app.store().get(UI_ALBUM_CAST_KEY).unwrap();
    assert_eq!(cast.value["total"], 3);
    let groups = cast.value["groups"].as_array().unwrap();
    assert_eq!(groups[0]["role"], "primary");
    assert_eq!(groups[1]["role"], "featured");
    assert_eq!(groups[2]["role"], "producer");

    let tracks = app.store().get(UI_ALBUM_TRACKS_KEY).unwrap();
    assert_eq!(tracks.value["available"].as_array().unwrap().len(), 2);
    assert_eq!(tracks.value["wanted"].as_array().unwrap().len(), 1);
    assert_eq!(tracks.value["total_duration_ms"], 440_000);

    fixture
        .rpc(&cookie, "ui.album_toggle_like", json!(null))
        .await;
    wait_slice(&fixture, "album saved", UI_ALBUM_LIKE_KEY, |v| {
        v["liked"] == true
    })
    .await;

    fixture
        .rpc(&cookie, "ui.album_play_all", json!({ "shuffle": false }))
        .await;
    wait_slice(&fixture, "album playing", UI_ALBUM_PLAY_KEY, |v| {
        v["playing_from"] == true && v["active_index"] == 0
    })
    .await;
    assert_eq!(
        app.store().get(sc_player::QUEUE_KEY).unwrap().value["tracks"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn album_offline_save_updates_save_slice_and_offline_copy_flag() {
    let api = Server::start(album_answer).await;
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
        .rpc(&cookie, "ui.album_mount", json!({ "id": "alb-outrun" }))
        .await;
    let initial_hero = wait_slice(&fixture, "album hero loaded", UI_ALBUM_HERO_KEY, |v| {
        v["loaded"] == true
    })
    .await;
    assert_eq!(initial_hero["offline_copy"], false);

    let initial_save = wait_slice(&fixture, "album save ready", UI_ALBUM_SAVE_KEY, |v| {
        v["total"] == 2 && v["saved"] == 0
    })
    .await;
    assert_eq!(initial_save["caching"], false);

    let queued = fixture
        .rpc(&cookie, "ui.album_save_cache", json!(null))
        .await;
    assert_eq!(queued, json!(2));

    let done_save = wait_slice(
        &fixture,
        "album offline save done",
        UI_ALBUM_SAVE_KEY,
        |v| v["total"] == 2 && v["saved"] == 2 && v["caching"] == false,
    )
    .await;
    assert_eq!(done_save["saved"], 2);

    wait_slice(
        &fixture,
        "album hero offlineCopy flag set",
        UI_ALBUM_HERO_KEY,
        |v| v["offline_copy"] == true,
    )
    .await;

    let cache = fixture.host.app().state::<Cache>();
    assert!(cache.is_cached("soundcloud:tracks:201"));
    assert!(cache.is_cached("soundcloud:tracks:202"));
    assert!(cache.is_pinned("soundcloud:tracks:201"));
    assert!(cache.is_pinned("soundcloud:tracks:202"));
    assert!(!cache.is_cached("soundcloud:tracks:203"));
}
