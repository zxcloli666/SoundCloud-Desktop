mod common;

use std::sync::{Arc, Mutex};

use common::eventually;
use sc_api::testing::{Hit, Reply, Server, endpoints};
use scd_host::{
    UI_PLAYLIST_CURATOR_KEY, UI_PLAYLIST_HERO_KEY, UI_PLAYLIST_LEDGER_KEY, UI_PLAYLIST_LIKE_KEY,
    UI_PLAYLIST_MORE_KEY, UI_PLAYLIST_PICKER_KEY, UI_PLAYLIST_PLAY_KEY, UI_PLAYLIST_RIBBON_KEY,
    UI_PLAYLIST_TRACKS_KEY,
};
use serde_json::{Value, json};

fn track(id: u64, title: &str, artist: &str, genre: &str, year: u32) -> Value {
    json!({
        "id": id,
        "urn": format!("soundcloud:tracks:{id}"),
        "title": title,
        "genre": genre,
        "release_year": year,
        "duration": 200_000,
        "playback_count": 1000 + id,
        "likes_count": 50 + id,
        "artwork_url": format!("https://i1.sndcdn.com/artworks-{id}-large.jpg"),
        "user": {
            "id": id + 100,
            "urn": format!("soundcloud:users:{}", id + 100),
            "username": artist,
        }
    })
}

fn playlist_answer(state: &Arc<Mutex<(String, String)>>, hit: &Hit) -> Reply {
    let path = hit.path.split('?').next().unwrap_or(&hit.path);
    let (title, sharing) = state.lock().unwrap().clone();
    if hit.method == "PUT" && path == "/playlists/soundcloud%3Aplaylists%3A501" {
        if let Ok(v) = serde_json::from_str::<Value>(&hit.body)
            && let Some(t) = v.pointer("/playlist/title").and_then(Value::as_str)
        {
            state.lock().unwrap().0 = t.to_owned();
        }
        return Reply::json(200, "{}");
    }
    if hit.method == "PUT" && path == "/playlists/soundcloud%3Aplaylists%3A501/sharing" {
        if let Ok(v) = serde_json::from_str::<Value>(&hit.body)
            && let Some(s) = v.get("sharing").and_then(Value::as_str)
        {
            state.lock().unwrap().1 = s.to_owned();
        }
        return Reply::json(200, "{}");
    }
    let body = match (hit.method.as_str(), path) {
        ("GET", "/me") => return Reply::json(200, common::USER),
        ("GET", "/me/subscription") => json!({ "premium": true }),
        ("GET", "/playlists/soundcloud%3Aplaylists%3A501") => json!({
            "id": 501,
            "urn": "soundcloud:playlists:501",
            "title": title,
            "description": "Late cruise set",
            "sharing": sharing,
            "track_count": 3,
            "likes_count": 42,
            "duration": 600_000,
            "permalink_url": "https://soundcloud.com/loli/sets/night-drive?utm_source=app",
            "user": {
                "id": 7,
                "urn": "soundcloud:users:7",
                "username": "loli",
                "followers_count": 120,
                "track_count": 8
            }
        }),
        ("GET", "/playlists/soundcloud%3Aplaylists%3A501/tracks") => json!({
            "collection": [
                track(101, "Alpha", "Kavinsky", "Synthwave", 2013),
                track(102, "Beta", "Lorn", "Ambient", 2015),
                track(101, "Alpha", "Kavinsky", "Synthwave", 2013),
            ],
            "has_more": false
        }),
        ("GET", "/users/soundcloud%3Ausers%3A7") => json!({
            "id": 7,
            "urn": "soundcloud:users:7",
            "username": "loli",
            "followers_count": 120,
            "track_count": 8
        }),
        ("GET", "/users/soundcloud%3Ausers%3A7/playlists") | ("GET", "/me/playlists") => json!({
            "collection": [
                {
                    "id": 501,
                    "urn": "soundcloud:playlists:501",
                    "title": title,
                    "track_count": 3,
                    "sharing": sharing,
                    "user": { "id": 7, "urn": "soundcloud:users:7", "username": "loli" }
                },
                {
                    "id": 502,
                    "urn": "soundcloud:playlists:502",
                    "title": "After Hours",
                    "track_count": 5,
                    "sharing": "private",
                    "user": { "id": 7, "urn": "soundcloud:users:7", "username": "loli" }
                }
            ],
            "has_more": false
        }),
        ("GET", "/likes/playlists/soundcloud%3Aplaylists%3A501") => json!({ "liked": false }),
        ("POST", "/likes/playlists/soundcloud%3Aplaylists%3A501")
        | ("DELETE", "/likes/playlists/soundcloud%3Aplaylists%3A501")
        | ("POST", "/playlists/soundcloud%3Aplaylists%3A501/tracks")
        | ("PUT", "/playlists/soundcloud%3Aplaylists%3A501")
        | ("PUT", "/playlists/soundcloud%3Aplaylists%3A501/sharing")
        | ("POST", "/likes/tracks/soundcloud%3Atracks%3A101")
        | ("POST", "/events") => json!({}),
        ("GET", "/me/playlists/with/soundcloud%3Atracks%3A101") => json!({
            "playlists": ["soundcloud:playlists:501"]
        }),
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
async fn playlist_page_slices_edits_play_and_picker() {
    let state = Arc::new(Mutex::new(("Night Drive".to_owned(), "public".to_owned())));
    let api_state = state.clone();
    let api = Server::start(move |hit| playlist_answer(&api_state, hit)).await;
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
        .rpc(
            &cookie,
            "ui.playlist_mount",
            json!({ "urn": "soundcloud:playlists:501" }),
        )
        .await;

    let hero = wait_slice(
        &fixture,
        "playlist hero loaded",
        UI_PLAYLIST_HERO_KEY,
        |v| v["loaded"] == true,
    )
    .await;
    let tracks = wait_slice(
        &fixture,
        "playlist tracks loaded",
        UI_PLAYLIST_TRACKS_KEY,
        |v| v["tracks"].as_array().is_some_and(|a| a.len() == 3),
    )
    .await;

    assert_eq!(hero["title"], "Night Drive");
    assert_eq!(hero["isOwner"], true);
    assert_eq!(hero["canArrange"], true);

    let ledger = app.store().get(UI_PLAYLIST_LEDGER_KEY).unwrap();
    assert_eq!(ledger.value["distinctArtists"], 2);
    assert_eq!(ledger.value["distinctGenres"], 2);
    assert_eq!(ledger.value["yearFrom"], 2013);
    assert_eq!(ledger.value["yearTo"], 2015);

    let ribbon = app.store().get(UI_PLAYLIST_RIBBON_KEY).unwrap();
    assert_eq!(ribbon.value["bars"].as_array().unwrap().len(), 3);

    let list = tracks["tracks"].as_array().unwrap();
    assert_eq!(list[0]["key"], "soundcloud:tracks:101");
    assert_eq!(list[2]["key"], "soundcloud:tracks:101#2");

    let curator = app.store().get(UI_PLAYLIST_CURATOR_KEY).unwrap();
    assert_eq!(curator.value["username"], "loli");
    assert_eq!(curator.value["description"], "Late cruise set");

    wait_slice(&fixture, "more crates loaded", UI_PLAYLIST_MORE_KEY, |v| {
        v["playlists"].as_array().is_some_and(|a| a.len() == 1)
    })
    .await;

    let tracks_ver_before_like = app.store().get(UI_PLAYLIST_TRACKS_KEY).unwrap().version;
    let hero_ver_before_like = app.store().get(UI_PLAYLIST_HERO_KEY).unwrap().version;
    fixture
        .rpc(&cookie, "ui.playlist_toggle_like", json!(null))
        .await;
    wait_slice(&fixture, "playlist liked", UI_PLAYLIST_LIKE_KEY, |v| {
        v["liked"] == true && v["count"] == 43
    })
    .await;
    assert_eq!(
        app.store().get(UI_PLAYLIST_TRACKS_KEY).unwrap().version,
        tracks_ver_before_like
    );
    assert_eq!(
        app.store().get(UI_PLAYLIST_HERO_KEY).unwrap().version,
        hero_ver_before_like
    );

    let dupes = fixture
        .rpc(&cookie, "ui.playlist_duplicates", json!(null))
        .await;
    assert_eq!(dupes.as_array().unwrap().len(), 1);

    fixture
        .rpc(
            &cookie,
            "ui.playlist_edit",
            json!({ "title": "Night Drive II", "description": "Updated note" }),
        )
        .await;
    wait_slice(&fixture, "playlist renamed", UI_PLAYLIST_HERO_KEY, |v| {
        v["title"] == "Night Drive II"
    })
    .await;
    assert_eq!(
        app.store().get(UI_PLAYLIST_TRACKS_KEY).unwrap().version,
        tracks_ver_before_like
    );

    fixture
        .rpc(
            &cookie,
            "ui.playlist_set_sharing",
            json!({ "sharing": "private" }),
        )
        .await;
    wait_slice(&fixture, "sharing updated", UI_PLAYLIST_HERO_KEY, |v| {
        v["sharing"] == "private"
    })
    .await;

    fixture
        .rpc(
            &cookie,
            "ui.playlist_move_track",
            json!({ "from": 1, "to": 0 }),
        )
        .await;
    wait_slice(&fixture, "track moved", UI_PLAYLIST_TRACKS_KEY, |v| {
        v["tracks"][0]["urn"] == "soundcloud:tracks:102"
    })
    .await;

    fixture
        .rpc(&cookie, "ui.playlist_play_track", json!({ "index": 0 }))
        .await;
    wait_slice(&fixture, "playing track 0", UI_PLAYLIST_PLAY_KEY, |v| {
        v["playingFrom"] == true && v["activeIndex"] == 0
    })
    .await;

    fixture
        .rpc(
            &cookie,
            "ui.open_playlist_picker",
            json!({ "urn": "soundcloud:tracks:101" }),
        )
        .await;
    wait_slice(&fixture, "picker opened", UI_PLAYLIST_PICKER_KEY, |v| {
        v["open"] == true && v["playlists"].as_array().is_some_and(|a| a.len() == 2)
    })
    .await;
    fixture.rpc(&cookie, "ui.picker_close", json!(null)).await;
    wait_slice(&fixture, "picker closed", UI_PLAYLIST_PICKER_KEY, |v| {
        v["open"] == false
    })
    .await;
}
