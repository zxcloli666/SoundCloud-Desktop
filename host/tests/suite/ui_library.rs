use crate::common;

use common::eventually;
use sc_api::testing::{Hit, Reply, Server, endpoints};
use scd_host::{UI_LIBRARY_COLLECTION_KEY, UI_LIBRARY_HUB_KEY, UI_LIBRARY_LAYOUT_KEY};
use serde_json::{Value, json};

fn track(id: u64, title: &str, artist: &str, genre: &str, plays: u64) -> Value {
    json!({
        "id": id, "urn": format!("soundcloud:tracks:{id}"), "title": title, "genre": genre,
        "duration": 180_000 + id * 1000, "playback_count": plays, "likes_count": plays / 10,
        "created_at": "2026-12-01T10:00:00Z",
        "artwork_url": format!("https://i1.sndcdn.com/artworks-{id}-large.jpg"),
        "user": { "id": id + 100, "urn": format!("soundcloud:users:{}", id + 100), "username": artist }
    })
}

fn playlist(id: u64, title: &str, owner: &str, genre: &str, ptype: Option<&str>) -> Value {
    json!({
        "id": id, "urn": format!("soundcloud:playlists:{id}"), "title": title, "genre": genre,
        "playlist_type": ptype, "track_count": 2, "likes_count": 12, "sharing": "public",
        "user": { "id": id + 200, "urn": format!("soundcloud:users:{}", id + 200), "username": owner }
    })
}

fn lib_answer(hit: &Hit) -> Reply {
    let path = hit.path.split('?').next().unwrap_or("");
    let body = match path {
        "/me" => return Reply::json(200, common::USER),
        "/me/subscription" => json!({ "premium": true }),
        "/me/likes/tracks" => json!({
            "collection": [
                track(10, "Nightcall", "Kavinsky", "Synthwave", 5000),
                track(11, "Resonance", "HOME", "Synthwave", 9000),
                track(12, "Archangel", "Burial", "Dubstep", 3000),
            ],
            "has_more": false
        }),
        "/me/playlists" => json!({
            "collection": [playlist(50, "Late Night", "Loli", "Synthwave", None)],
            "has_more": false
        }),
        "/me/likes/playlists" => json!({
            "collection": [
                playlist(51, "Ambient Mix", "Mina", "Ambient", None),
                playlist(52, "OutRun LP", "Kavinsky", "Synthwave", Some("album")),
            ],
            "has_more": false
        }),
        "/playlists/soundcloud%3Aplaylists%3A50/tracks" => json!({
            "collection": [
                track(10, "Nightcall", "Kavinsky", "Synthwave", 5000),
                track(11, "Resonance", "HOME", "Synthwave", 9000),
            ],
            "has_more": false
        }),
        "/dislikes" => json!({
            "collection": [
                track(20, "Skip One", "Skipper", "Pop", 100),
                track(21, "Skip Two", "Skipper", "Pop", 200),
            ]
        }),
        "/superlikes" => json!({
            "collection": [track(10, "Nightcall", "Kavinsky", "Synthwave", 5000)]
        }),
        "/superlikes/quota" => json!({ "used": 1, "limit": Value::Null }),
        "/me/followings" => json!({
            "collection": [{ "id": 110, "urn": "soundcloud:users:110", "username": "Kavinsky", "followers_count": 4200 }],
            "has_more": false
        }),
        "/me/followings/tracks" => json!({
            "collection": [track(30, "Fresh Drop", "Kavinsky", "Synthwave", 800)],
            "has_more": false
        }),
        "/history" => json!({
            "collection": [{
                "id": "h1", "trackUrn": "soundcloud:tracks:10", "title": "Nightcall",
                "artistName": "Kavinsky", "duration": 190000, "playedAt": "2026-12-03T01:00:00Z"
            }],
            "hasMore": false
        }),
        p if p.starts_with("/tracks/") && p.ends_with("/stream") => return common::answer(hit),
        "/audio/1" => return common::answer(hit),
        _ => json!({}),
    };
    Reply::json(200, &body.to_string())
}

async fn wait_slice(
    fixture: &common::Fixture,
    label: &str,
    key: &'static str,
    pred: impl Fn(&Value) -> bool + Copy,
) {
    eventually(label, || {
        let store = fixture.host.app().store().clone();
        async move { store.get(key).is_some_and(|v| pred(&v.value)) }
    })
    .await;
}

async fn start_lib() -> (Server, common::Fixture, String) {
    let api = Server::start(lib_answer).await;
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
    (api, fixture, cookie)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn library_hub_soundprint_genre_filter_and_blocks() {
    let (api, fixture, cookie) = start_lib().await;
    fixture
        .rpc(&cookie, "ui.library_mount", json!({ "mode": "hub" }))
        .await;
    wait_slice(&fixture, "hub populated", UI_LIBRARY_HUB_KEY, |v| {
        v["likes"].as_array().is_some_and(|a| a.len() == 3)
            && v["liked_playlists"]
                .as_array()
                .is_some_and(|a| a.len() == 1)
            && v["liked_albums"].as_array().is_some_and(|a| a.len() == 1)
            && v["soundprint"]["has_data"] == true
    })
    .await;

    fixture
        .rpc(
            &cookie,
            "ui.library_set_genre",
            json!({ "genre": "Synthwave" }),
        )
        .await;
    wait_slice(&fixture, "hub genre filtered", UI_LIBRARY_HUB_KEY, |v| {
        v["genre"] == "Synthwave"
            && v["likes"].as_array().is_some_and(|a| a.len() == 2)
            && v["liked_playlists"]
                .as_array()
                .is_some_and(|a| a.is_empty())
            && v["liked_albums"].as_array().is_some_and(|a| a.len() == 1)
    })
    .await;

    fixture
        .rpc(
            &cookie,
            "ui.appearance_layout_toggle",
            json!({ "scope": "library", "id": "local" }),
        )
        .await;
    wait_slice(&fixture, "local hidden", UI_LIBRARY_LAYOUT_KEY, |v| {
        v["blocks"]
            .as_array()
            .is_some_and(|b| !b.contains(&json!("local")))
    })
    .await;

    fixture
        .rpc(
            &cookie,
            "ui.appearance_layout_reset_group",
            json!({ "group": "library" }),
        )
        .await;
    wait_slice(&fixture, "blocks reset", UI_LIBRARY_LAYOUT_KEY, |v| {
        v["blocks"]
            .as_array()
            .is_some_and(|b| b.contains(&json!("local")))
    })
    .await;

    fixture
        .rpc(&cookie, "ui.library_mount", json!({ "mode": "none" }))
        .await;
    drop(api);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn library_collection_filter_sort_and_play_rules() {
    let (api, fixture, cookie) = start_lib().await;
    fixture
        .rpc(
            &cookie,
            "ui.library_mount",
            json!({ "mode": "collection", "section": "likes" }),
        )
        .await;
    wait_slice(&fixture, "likes loaded", UI_LIBRARY_COLLECTION_KEY, |v| {
        v["section"] == "likes" && v["tracks"].as_array().is_some_and(|a| a.len() == 3)
    })
    .await;

    fixture
        .rpc(&cookie, "settings.patch", json!({ "likes_sort": "plays" }))
        .await;
    wait_slice(
        &fixture,
        "likes sorted by plays",
        UI_LIBRARY_COLLECTION_KEY,
        |v| {
            v["sort"] == "plays"
                && v["orderable"] == false
                && v["tracks"][0]["urn"] == "soundcloud:tracks:11"
        },
    )
    .await;

    fixture
        .rpc(
            &cookie,
            "ui.library_set_filter",
            json!({ "query": "burial" }),
        )
        .await;
    wait_slice(&fixture, "likes filtered", UI_LIBRARY_COLLECTION_KEY, |v| {
        v["tracks"]
            .as_array()
            .is_some_and(|a| a.len() == 1 && a[0]["urn"] == "soundcloud:tracks:12")
    })
    .await;

    fixture
        .rpc(
            &cookie,
            "ui.library_play_track",
            json!({ "source": "likes", "urn": "soundcloud:tracks:12" }),
        )
        .await;
    wait_slice(&fixture, "filtered play queue", sc_player::QUEUE_KEY, |q| {
        q["tracks"] == json!(["soundcloud:tracks:12"]) && q["context"].is_null()
    })
    .await;

    fixture
        .rpc(
            &cookie,
            "ui.library_play_playlist",
            json!({ "urn": "soundcloud:playlists:50" }),
        )
        .await;
    wait_slice(&fixture, "playlist play queue", sc_player::QUEUE_KEY, |q| {
        q["tracks"] == json!(["soundcloud:tracks:10", "soundcloud:tracks:11"])
            && q["context"]["kind"] == "playlist"
    })
    .await;

    fixture
        .rpc(
            &cookie,
            "ui.library_mount",
            json!({ "mode": "collection", "section": "dislikes" }),
        )
        .await;
    wait_slice(
        &fixture,
        "dislikes loaded",
        UI_LIBRARY_COLLECTION_KEY,
        |v| {
            v["section"] == "dislikes"
                && v["filter"] == ""
                && v["tracks"].as_array().is_some_and(|a| a.len() == 2)
        },
    )
    .await;

    fixture
        .rpc(
            &cookie,
            "ui.library_play_track",
            json!({ "source": "dislikes", "urn": "soundcloud:tracks:20" }),
        )
        .await;
    wait_slice(
        &fixture,
        "dislike single track",
        sc_player::QUEUE_KEY,
        |q| q["tracks"] == json!(["soundcloud:tracks:20"]) && q["context"].is_null(),
    )
    .await;

    fixture
        .rpc(&cookie, "ui.library_mount", json!({ "mode": "none" }))
        .await;
    drop(api);
}
