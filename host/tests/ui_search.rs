mod common;

use common::eventually;
use sc_api::testing::{Hit, Reply, Server, endpoints};
use scd_host::{
    UI_SEARCH_COLLECTIONS_KEY, UI_SEARCH_HEADER_KEY, UI_SEARCH_LYRICS_KEY, UI_SEARCH_MOMENTS_KEY,
    UI_SEARCH_STATE_KEY, UI_SEARCH_STRIPS_KEY, UI_SEARCH_TRACKS_KEY,
};
use serde_json::{Value, json};

fn track(id: u64, title: &str, artist: &str, access: Option<&str>) -> Value {
    let mut v = json!({
        "id": id, "urn": format!("soundcloud:tracks:{id}"), "title": title, "genre": "Synthwave",
        "duration": 210_000, "playback_count": 4000 + id * 100, "likes_count": 300 + id,
        "artwork_url": format!("https://i1.sndcdn.com/artworks-{id}-large.jpg"),
        "user": { "id": id + 100, "urn": format!("soundcloud:users:{}", id + 100), "username": artist }
    });
    if let Some(a) = access {
        v["access"] = json!(a);
    }
    v
}

fn playlist(id: u64, title: &str, owner: &str) -> Value {
    json!({
        "id": id, "urn": format!("soundcloud:playlists:{id}"), "title": title,
        "track_count": 2, "likes_count": 15, "sharing": "public",
        "user": { "id": id + 200, "urn": format!("soundcloud:users:{}", id + 200), "username": owner }
    })
}

fn search_answer(hit: &Hit) -> Reply {
    let (path, qs) = hit.path.split_once('?').unwrap_or((&hit.path, ""));
    let page = qs
        .split('&')
        .find_map(|p| p.strip_prefix("page="))
        .unwrap_or("0");
    let body = match path {
        "/me" => return Reply::json(200, common::USER),
        "/me/subscription" => json!({ "premium": true }),
        "/search/db/tracks" if page == "0" => json!({
            "collection": [
                track(10, "Night Drive", "Kavinsky", None),
                track(11, "Snip Preview", "Locked", Some("preview")),
                track(12, "Midnight Echo", "Lorn", None),
            ],
            "has_more": true
        }),
        "/search/db/tracks" => json!({
            "collection": [track(13, "Page Two", "HOME", None)],
            "has_more": false
        }),
        "/search/lyrics" => json!({
            "collection": [{
                "track": track(14, "Lyric Hit", "Burial", None),
                "matchedLine": "synthetic rain across the neon road",
                "score": 0.92
            }],
            "has_more": false
        }),
        "/search/db/artists" => json!({
            "collection": [{
                "id": "art-1", "name": "Kavinsky", "confidence": 0.99,
                "track_count_primary": 12, "track_count_featured": 1, "album_count": 2,
                "monthly_listeners": 50000, "trending": 1.0, "popularity": 9.0, "tags": [], "star": false
            }],
            "has_more": false
        }),
        "/search/db/users" | "/users" => json!({
            "collection": [{ "id": 110, "urn": "soundcloud:users:110", "username": "KavinskySC" }],
            "has_more": false
        }),
        "/search/db/playlists" | "/playlists" => json!({
            "collection": [playlist(50, "Drive Mix", "Loli")],
            "has_more": false
        }),
        "/search/db/albums" => json!({
            "collection": [{
                "id": "alb-1", "title": "OutRun", "type": "album", "release_year": 2013,
                "confidence": 0.95, "primary_artist": { "id": "art-1", "name": "Kavinsky" },
                "track_count": 2, "total_duration_ms": 420000, "popularity": 8.0, "star": false
            }],
            "has_more": false
        }),
        "/tracks" => json!({
            "collection": [track(20, "SC Live Track", "LiveUser", None)],
            "has_more": false
        }),
        "/search/vibe" => json!({
            "items": [track(30, "Vibe Drift", "Lorn", None)],
            "atmosphere": { "topGenres": ["lofi"] },
            "status": "ready"
        }),
        "/playlists/soundcloud%3Aplaylists%3A50/tracks" => json!({
            "collection": [
                track(51, "Playlist Track One", "Loli", None),
                track(52, "Playlist Track Two", "Loli", None),
            ],
            "has_more": false
        }),
        "/albums/alb-1" => json!({
            "id": "alb-1", "title": "OutRun", "type": "album",
            "tracks": [track(61, "Album Track One", "Kavinsky", None)]
        }),
        "/artists/art-1/tracks" => json!({
            "collection": [track(71, "Artist Top Track", "Kavinsky", None)]
        }),
        "/resolve" if qs.contains("gone") => return Reply::json(404, "{}"),
        "/resolve" => json!({ "urn": "soundcloud:tracks:99" }),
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
) -> Value {
    eventually(label, || {
        let store = fixture.host.app().store().clone();
        async move { store.get(key).is_some_and(|v| pred(&v.value)) }
    })
    .await;
    (*fixture.host.app().store().get(key).unwrap().value).clone()
}

async fn boot() -> (Server, common::Fixture, String) {
    let api = Server::start(search_answer).await;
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
        .rpc(&cookie, "ui.search_mount", json!({ "mounted": true }))
        .await;
    (api, fixture, cookie)
}

async fn type_now(f: &common::Fixture, c: &str, text: &str) {
    f.rpc(
        c,
        "library.type",
        json!({ "box": "search", "text": text, "now": true }),
    )
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn catalog_search_paging_kinds_and_play_rules() {
    let (_api, f, c) = boot().await;
    type_now(&f, &c, "night").await;
    let tracks = wait_slice(&f, "catalog tracks", UI_SEARCH_TRACKS_KEY, |v| {
        v["tracks"].as_array().is_some_and(|a| a.len() == 3)
    })
    .await;
    let lyrics = wait_slice(&f, "catalog lyrics", UI_SEARCH_LYRICS_KEY, |v| {
        v["hits"].as_array().is_some_and(|a| a.len() == 1)
    })
    .await;
    let strips = wait_slice(&f, "catalog strips", UI_SEARCH_STRIPS_KEY, |v| {
        v["chips"].as_array().is_some_and(|a| a.len() == 4)
    })
    .await;
    assert_eq!(tracks["more"], true);
    assert_eq!(tracks["tracks"][1]["locked"], true);
    assert_eq!(
        lyrics["hits"][0]["matchedLine"],
        "synthetic rain across the neon road"
    );
    assert_eq!(strips["chips"].as_array().unwrap().len(), 4);

    f.rpc(&c, "ui.search_more", json!({ "scope": "tracks" }))
        .await;
    let paged = wait_slice(&f, "page 2 loaded", UI_SEARCH_TRACKS_KEY, |v| {
        v["tracks"].as_array().is_some_and(|a| a.len() == 4)
    })
    .await;
    assert_eq!(paged["more"], false);

    assert_eq!(
        f.rpc(
            &c,
            "ui.search_play_track",
            json!({ "source": "tracks", "urn": "soundcloud:tracks:10" }),
        )
        .await,
        json!(true)
    );
    let queue = wait_slice(&f, "queue skips preview", "player.queue", |v| {
        v["tracks"].as_array().is_some_and(|a| a.len() == 3)
    })
    .await;
    assert_eq!(
        queue["tracks"],
        json!([
            "soundcloud:tracks:10",
            "soundcloud:tracks:12",
            "soundcloud:tracks:13"
        ])
    );

    let header = wait_slice(&f, "history updated", UI_SEARCH_HEADER_KEY, |v| {
        v["history"]
            .as_array()
            .is_some_and(|h| h.first() == Some(&json!("night")))
    })
    .await;
    assert_eq!(header["searching"], true);

    f.rpc(&c, "library.search_prefs", json!({ "layout": "list" }))
        .await;
    f.rpc(&c, "ui.search_set_kind", json!({ "kind": "playlists" }))
        .await;
    wait_slice(&f, "playlists kind", UI_SEARCH_STATE_KEY, |v| {
        v["kind"] == "playlists"
    })
    .await;
    let cols = wait_slice(&f, "playlists loaded", UI_SEARCH_COLLECTIONS_KEY, |v| {
        v["playlists"].as_array().is_some_and(|a| a.len() == 1)
    })
    .await;
    assert_eq!(cols["playlists"][0]["title"], "Drive Mix");

    for (method, arg) in [
        (
            "ui.search_play_collection",
            json!({ "kind": "playlist", "id": "soundcloud:playlists:50" }),
        ),
        (
            "ui.search_play_collection",
            json!({ "kind": "album", "id": "alb-1" }),
        ),
        ("ui.search_play_artist", json!({ "id": "art-1" })),
    ] {
        assert_eq!(f.rpc(&c, method, arg).await, json!(true));
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn genre_vibe_soundcloud_links_and_moments_work() {
    let (_api, f, c) = boot().await;
    f.rpc(&c, "ui.search_pick_genre", json!({ "genre": "lofi" }))
        .await;
    let vibe = wait_slice(&f, "vibe ready", UI_SEARCH_TRACKS_KEY, |v| {
        v["mode"] == "vibe" && v["tracks"].as_array().is_some_and(|a| a.len() == 1)
    })
    .await;
    assert_eq!(vibe["tracks"][0]["title"], "Vibe Drift");

    f.rpc(&c, "library.search_prefs", json!({ "mode": "soundcloud" }))
        .await;
    let sc = wait_slice(&f, "soundcloud ready", UI_SEARCH_TRACKS_KEY, |v| {
        v["mode"] == "soundcloud" && v["tracks"].as_array().is_some_and(|a| a.len() == 1)
    })
    .await;
    wait_slice(&f, "soundcloud strips", UI_SEARCH_STRIPS_KEY, |v| {
        v["mode"] == "soundcloud"
            && v["scPlaylistChips"]
                .as_array()
                .is_some_and(|a| a.len() == 1)
    })
    .await;
    assert_eq!(sc["tracks"][0]["title"], "SC Live Track");

    f.rpc(&c, "library.search_prefs", json!({ "view": "moments" }))
        .await;
    let moments = wait_slice(&f, "moments ready", UI_SEARCH_MOMENTS_KEY, |v| {
        v["status"] == "ready" && v["tracks"].as_array().is_some_and(|a| a.len() == 1)
    })
    .await;
    assert_eq!(moments["tail"], true);

    f.rpc(&c, "library.search_prefs", json!({ "view": "covers" }))
        .await;
    type_now(&f, &c, "https://soundcloud.com/a/b").await;
    let resolved = wait_slice(&f, "link resolved", UI_SEARCH_HEADER_KEY, |v| {
        v["link"]["status"] == "resolved"
    })
    .await;
    assert_eq!(resolved["link"]["route"], "/track/soundcloud%3Atracks%3A99");

    type_now(&f, &c, "https://soundcloud.com/a/gone").await;
    let failed = wait_slice(&f, "link failed", UI_SEARCH_HEADER_KEY, |v| {
        v["link"]["status"] == "failed"
    })
    .await;
    assert_eq!(failed["link"]["failure"], "notFound");
}
