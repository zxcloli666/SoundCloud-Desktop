use crate::common;

use std::sync::{Arc, Mutex};

use common::eventually;
use sc_api::testing::{Hit, Reply, Server, endpoints};
use scd_host::{UI_LIBRARY_COLLECTION_KEY, UI_LIBRARY_LAYOUT_KEY};
use serde_json::{Value, json};

fn track(id: u64, title: &str, artist: &str) -> Value {
    json!({
        "id": id, "urn": format!("soundcloud:tracks:{id}"), "title": title, "genre": "Synthwave",
        "duration": 180_000 + id * 1000, "playback_count": 1000 + id, "likes_count": 50 + id,
        "artwork_url": format!("https://i1.sndcdn.com/artworks-{id}-large.jpg"),
        "user": { "id": id + 100, "urn": format!("soundcloud:users:{}", id + 100), "username": artist }
    })
}

fn playlist(id: u64, title: &str, owner: &str, ptype: Option<&str>) -> Value {
    json!({
        "id": id, "urn": format!("soundcloud:playlists:{id}"), "title": title,
        "playlist_type": ptype, "track_count": 2, "likes_count": 12, "sharing": "public",
        "user": { "id": id + 200, "urn": format!("soundcloud:users:{}", id + 200), "username": owner }
    })
}

fn lib_answer(calls: &Arc<Mutex<Vec<String>>>, hit: &Hit) -> Reply {
    let path = hit.path.split('?').next().unwrap_or("");
    if hit.method == "POST" {
        calls
            .lock()
            .unwrap()
            .push(format!("{} {path} {}", hit.method, hit.body));
    }
    let body = match path {
        "/me" => return Reply::json(200, common::USER),
        "/me/subscription" => json!({ "premium": true }),
        "/me/likes/tracks" => json!({
            "collection": [track(10, "Nightcall", "Kavinsky"), track(11, "Resonance", "HOME")],
            "has_more": false
        }),
        "/me/playlists" => json!({
            "collection": [playlist(50, "Late Night", "Loli", None)],
            "has_more": false
        }),
        "/me/likes/playlists" => json!({
            "collection": [
                playlist(51, "Ambient Mix", "Mina", None),
                playlist(52, "OutRun LP", "Kavinsky", Some("album")),
            ],
            "has_more": false
        }),
        "/me/followings" => json!({
            "collection": [{ "id": 110, "urn": "soundcloud:users:110", "username": "Kavinsky", "followers_count": 4200 }],
            "has_more": false
        }),
        "/history" => json!({
            "collection": [{
                "id": "h1", "trackUrn": "soundcloud:tracks:10", "title": "Nightcall",
                "artistName": "Kavinsky", "duration": 190000, "playedAt": "2026-12-03T01:00:00Z"
            }],
            "hasMore": false
        }),
        "/history/stats" => json!({
            "period": "week", "unit": "day", "from": "2026-11-23", "to": "2026-11-29",
            "totals": { "plays": 12, "listenedMs": 240000, "tracks": 3, "artists": 2 },
            "previous": { "plays": 6, "listenedMs": 120000, "tracks": 2, "artists": 1 },
            "topTracks": [{
                "trackUrn": "soundcloud:tracks:10", "title": "Nightcall", "artistName": "Kavinsky",
                "duration": 190000, "plays": 8, "listenedMs": 160000
            }],
            "topArtists": [{ "artistName": "Kavinsky", "plays": 8, "tracks": 1, "listenedMs": 160000 }],
            "timeline": [{ "date": "2026-11-24", "plays": 5, "listenedMs": 100000 }],
            "rhythm": [{ "weekday": 1, "hour": 21, "plays": 5 }]
        }),
        "/superlikes" => json!({
            "collection": [track(10, "Nightcall", "Kavinsky"), track(11, "Resonance", "HOME")]
        }),
        "/superlikes/quota" => json!({ "used": 2, "limit": Value::Null }),
        "/me/likes/tracks/order" | "/superlikes/order" => json!({ "ok": true }),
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
async fn library_collection_sections_reset_order_and_quick_pin() {
    let calls = Arc::new(Mutex::new(Vec::new()));
    let api_calls = Arc::clone(&calls);
    let api = Server::start(move |hit| lib_answer(&api_calls, hit)).await;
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
        .rpc(
            &cookie,
            "ui.library_mount",
            json!({ "mode": "collection", "section": "playlists" }),
        )
        .await;
    let playlists = wait_slice(
        &fixture,
        "playlists loaded",
        UI_LIBRARY_COLLECTION_KEY,
        |v| {
            v["section"] == "playlists"
                && v["created_playlists"]
                    .as_array()
                    .is_some_and(|a| a.len() == 1)
                && v["liked_playlists"]
                    .as_array()
                    .is_some_and(|a| a.len() == 1)
                && v["liked_albums"].as_array().is_some_and(|a| a.len() == 1)
        },
    )
    .await;
    assert_eq!(playlists["created_playlists"][0]["title"], "Late Night");

    fixture
        .rpc(
            &cookie,
            "ui.library_mount",
            json!({ "mode": "collection", "section": "following" }),
        )
        .await;
    let following = wait_slice(
        &fixture,
        "following loaded",
        UI_LIBRARY_COLLECTION_KEY,
        |v| v["section"] == "following" && v["users"].as_array().is_some_and(|a| a.len() == 1),
    )
    .await;
    assert_eq!(following["users"][0]["username"], "Kavinsky");

    fixture
        .rpc(
            &cookie,
            "ui.library_mount",
            json!({ "mode": "collection", "section": "history" }),
        )
        .await;
    let history = wait_slice(&fixture, "history loaded", UI_LIBRARY_COLLECTION_KEY, |v| {
        v["section"] == "history" && v["history"].as_array().is_some_and(|a| a.len() == 1)
    })
    .await;
    assert_eq!(history["history"][0]["track_urn"], "soundcloud:tracks:10");

    fixture
        .rpc(
            &cookie,
            "ui.library_mount",
            json!({ "mode": "collection", "section": "stats" }),
        )
        .await;
    let stats = wait_slice(&fixture, "stats loaded", UI_LIBRARY_COLLECTION_KEY, |v| {
        v["section"] == "stats" && v["stats"].is_object()
    })
    .await;
    assert_eq!(stats["stats"]["totals"]["plays"], 12);

    fixture
        .rpc(
            &cookie,
            "ui.library_mount",
            json!({ "mode": "collection", "section": "superlikes" }),
        )
        .await;
    wait_slice(
        &fixture,
        "superlikes loaded",
        UI_LIBRARY_COLLECTION_KEY,
        |v| {
            v["section"] == "superlikes"
                && v["orderable"] == true
                && v["tracks"].as_array().is_some_and(|a| a.len() == 2)
        },
    )
    .await;

    assert_eq!(
        fixture
            .rpc(
                &cookie,
                "ui.library_reset_order",
                json!({ "section": "superlikes" })
            )
            .await,
        json!(true)
    );
    assert!(
        calls
            .lock()
            .unwrap()
            .iter()
            .any(|c| c.starts_with("POST /superlikes/order ") && c.contains("\"reset\""))
    );

    fixture
        .rpc(&cookie, "settings.patch", json!({ "likes_sort": "plays" }))
        .await;
    assert_eq!(
        fixture
            .rpc(
                &cookie,
                "ui.library_reset_order",
                json!({ "section": "likes" })
            )
            .await,
        json!(true)
    );
    assert!(
        calls
            .lock()
            .unwrap()
            .iter()
            .any(|c| c.starts_with("POST /me/likes/tracks/order ") && c.contains("\"reset\""))
    );
    wait_slice(&fixture, "likesSort reset", sc_settings::SLICE_KEY, |v| {
        v["likes_sort"] == "default"
    })
    .await;

    let before = wait_slice(&fixture, "initial quick pins", UI_LIBRARY_LAYOUT_KEY, |v| {
        v["quick_pinned"].is_array()
    })
    .await;
    let was_pinned = before["quick_pinned"]
        .as_array()
        .unwrap()
        .contains(&json!("superlikes"));
    fixture
        .rpc(
            &cookie,
            "ui.library_toggle_quick_pin",
            json!({ "section": "superlikes" }),
        )
        .await;
    wait_slice(&fixture, "quick pin toggled", UI_LIBRARY_LAYOUT_KEY, |v| {
        v["quick_pinned"]
            .as_array()
            .is_some_and(|a| a.contains(&json!("superlikes")) != was_pinned)
    })
    .await;

    fixture
        .rpc(&cookie, "ui.library_mount", json!({ "mode": "none" }))
        .await;
    drop(api);
}
