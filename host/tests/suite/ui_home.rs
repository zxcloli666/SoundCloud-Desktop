use crate::common;

use common::eventually;
use sc_api::testing::{Hit, Reply, Server, endpoints};
use scd_host::{UI_HOME_LAYOUT_KEY, UI_HOME_SHELF_KEY, UI_HOME_UP_NEXT_KEY, UI_HOME_WAVE_KEY};
use serde_json::{Value, json};

fn track(id: u64, title: &str, artist_id: u64, artist: &str, access: Option<&str>) -> Value {
    let mut obj = json!({
        "id": id,
        "urn": format!("soundcloud:tracks:{id}"),
        "title": title,
        "duration": 210_000,
        "artwork_url": format!("https://i1.sndcdn.com/artworks-{id}-large.jpg"),
        "user": {
            "id": artist_id,
            "urn": format!("soundcloud:users:{artist_id}"),
            "username": artist,
            "avatar_url": format!("https://i1.sndcdn.com/avatars-{artist_id}-large.jpg"),
        }
    });
    if let Some(a) = access {
        obj["access"] = json!(a);
    }
    obj
}

fn hist(id: &str, urn: &str, title: &str, artist: &str, at: &str) -> Value {
    json!({
        "id": id,
        "trackUrn": urn,
        "title": title,
        "artistName": artist,
        "duration": 180_000,
        "playedAt": at,
    })
}

fn home_answer(hit: &Hit) -> Reply {
    let path = hit.path.split('?').next().unwrap_or("");
    match path {
        "/me" => Reply::json(200, common::USER),
        "/me/subscription" => Reply::json(200, r#"{"premium":false}"#),
        "/recommendations" => Reply::json(
            200,
            &json!({
                "clusters": [
                    {
                        "id": "wave",
                        "track_ids": [101, 102],
                        "tracks": [track(101, "Wave One", 1, "Artist A", None), track(102, "Wave Two", 2, "Artist B", None)]
                    },
                    {
                        "id": "same_vibe",
                        "track_ids": [201, 202],
                        "tracks": [track(201, "Vibe One", 3, "Artist C", None), track(202, "Vibe Two", 4, "Artist D", None)]
                    },
                    {
                        "id": "adjacent",
                        "track_ids": [301, 302],
                        "tracks": [track(301, "Neighbor Lead", 31, "Solo Artist", None), track(302, "Other Neighbor", 32, "Other Artist", None)],
                        "neighbors": [
                            { "artist_id": "31", "artist_name": "Solo Artist", "avatar_url": "https://i1.sndcdn.com/avatars-31-large.jpg", "track_id": 301 },
                            { "artist_id": "32", "artist_name": "Other Artist", "avatar_url": "https://i1.sndcdn.com/avatars-32-large.jpg", "track_id": 302 }
                        ]
                    }
                ]
            })
            .to_string(),
        ),
        "/artists/31/tracks" => Reply::json(
            200,
            &json!({
                "collection": [
                    track(301, "Neighbor Lead", 31, "Solo Artist", None),
                    track(310, "Preview Snip", 31, "Solo Artist", Some("preview")),
                    track(311, "Artist Top Two", 31, "Solo Artist", None),
                ]
            })
            .to_string(),
        ),
        "/me/likes/tracks" => Reply::json(
            200,
            &json!({
                "collection": [track(401, "Liked First", 41, "Liker A", None), track(402, "Liked Second", 42, "Liker B", None)],
                "next_href": Value::Null
            })
            .to_string(),
        ),
        "/history" => Reply::json(
            200,
            &json!({
                "collection": [
                    hist("h1", "soundcloud:tracks:501", "History A", "Hist A", "2026-12-03T01:00:00Z"),
                    hist("h2", "soundcloud:tracks:501", "History A", "Hist A", "2026-12-03T00:50:00Z"),
                    hist("h3", "soundcloud:tracks:502", "History B", "Hist B", "2026-12-03T00:40:00Z"),
                ],
                "hasMore": false
            })
            .to_string(),
        ),
        p if p.starts_with("/tracks/") && p.ends_with("/stream") => common::answer(hit),
        "/audio/1" => common::answer(hit),
        _ => Reply::json(200, "{}"),
    }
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

#[tokio::test]
async fn activity_refresh_waits_for_main_window_while_mini_is_visible() {
    let fixture = common::start_with(common::legacy_files).await;
    let app = fixture.host.app();
    common::wait_slice(&fixture, "validated auth", sc_auth::SLICE_KEY, |v| {
        v["validated"] == true
    })
    .await;
    fixture.host.set_surface("mini", true);
    let mut window = app.window().get();
    window.visible = false;
    fixture.host.set_window(window);
    fixture.host.set_surface("main", false);
    assert!(app.drawing());

    app.dispatch("ui.home_mount", json!({ "mounted": true }))
        .await
        .unwrap();
    app.dispatch("ui.home_refresh_activity", Value::Null)
        .await
        .unwrap();
    assert_eq!(fixture.api.count("/activity/live"), 0);

    window.visible = true;
    fixture.host.set_window(window);
    fixture.host.set_surface("main", true);
    eventually("activity refreshed", || async {
        fixture.api.count("/activity/live") > 0
    })
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn home_layout_toggle_and_reset_keeps_wave_locked() {
    let fixture = common::start().await;
    let cookie = fixture.login().await;

    let initial = fixture
        .host
        .app()
        .store()
        .get(UI_HOME_LAYOUT_KEY)
        .unwrap()
        .value;
    assert_eq!(initial["blocks"], json!(["river", "activity", "shelf"]));

    fixture
        .rpc(
            &cookie,
            "ui.appearance_layout_toggle",
            json!({ "scope": "home", "id": "moments" }),
        )
        .await;
    wait_slice(&fixture, "moments block visible", UI_HOME_LAYOUT_KEY, |v| {
        v["blocks"] == json!(["river", "activity", "moments", "shelf"])
    })
    .await;

    fixture
        .rpc(
            &cookie,
            "ui.appearance_layout_toggle",
            json!({ "scope": "stations", "id": "wave" }),
        )
        .await;
    let after_wave = fixture
        .host
        .app()
        .store()
        .get(UI_HOME_LAYOUT_KEY)
        .unwrap()
        .value;
    assert_eq!(after_wave["all_stations"][0]["hidden"], false);

    fixture
        .rpc(
            &cookie,
            "ui.appearance_layout_reset_group",
            json!({ "group": "home" }),
        )
        .await;
    wait_slice(&fixture, "blocks reset", UI_HOME_LAYOUT_KEY, |v| {
        v["blocks"] == json!(["river", "activity", "shelf"])
    })
    .await;
}

async fn mount_home(api: &Server) -> (common::Fixture, String) {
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
        .rpc(&cookie, "ui.home_mount", json!({ "mounted": true }))
        .await;
    (fixture, cookie)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn empty_wave_does_not_borrow_another_station() {
    let api = Server::start(|hit| {
        if hit.path.split('?').next() != Some("/recommendations") {
            return home_answer(hit);
        }
        Reply::json(
            200,
            &json!({
                "clusters": [{
                    "id": "same_vibe",
                    "track_ids": [201],
                    "tracks": [track(201, "Vibe One", 3, "Artist C", None)]
                }]
            })
            .to_string(),
        )
    })
    .await;
    let (fixture, cookie) = mount_home(&api).await;
    wait_slice(&fixture, "station loaded", UI_HOME_WAVE_KEY, |v| {
        v["loading"] == false && v["stations"] == json!(["wave", "same_vibe"])
    })
    .await;
    let wave = fixture
        .host
        .app()
        .store()
        .get(UI_HOME_WAVE_KEY)
        .unwrap()
        .value;
    assert_eq!(wave["active"], "wave");
    assert_eq!(wave["rows"], json!([]));
    assert_eq!(wave["mosaic_urns"], json!([]));
    assert_eq!(wave["can_play"], false);
    assert_eq!(
        fixture.rpc(&cookie, "ui.home_play_wave", json!(null)).await,
        false
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn home_play_rules_isolate_wave_clusters_artists_and_shelves() {
    let api = Server::start(home_answer).await;
    let (fixture, cookie) = mount_home(&api).await;

    wait_slice(&fixture, "wave loaded", UI_HOME_WAVE_KEY, |v| {
        v["rows"].as_array().is_some_and(|r| r.len() == 2)
    })
    .await;
    wait_slice(&fixture, "likes loaded", UI_HOME_SHELF_KEY, |v| {
        v["items"].as_array().is_some_and(|i| i.len() == 2)
    })
    .await;

    let started = fixture.rpc(&cookie, "ui.home_play_wave", json!(null)).await;
    assert_eq!(started, true);
    wait_slice(&fixture, "wave queue", sc_player::QUEUE_KEY, |q| {
        q["tracks"] == json!(["soundcloud:tracks:101", "soundcloud:tracks:102"])
            && q["context"]["kind"] == "wave"
    })
    .await;
    wait_slice(&fixture, "up next", UI_HOME_UP_NEXT_KEY, |u| {
        u["items"].as_array().is_some_and(|items| {
            items.len() == 1
                && items[0]["urn"] == "soundcloud:tracks:102"
                && items[0]["queue_index"] == 1
        })
    })
    .await;

    fixture
        .rpc(&cookie, "player.queue_remove", json!({ "index": 0 }))
        .await;
    wait_slice(&fixture, "detached up next", UI_HOME_UP_NEXT_KEY, |u| {
        u["items"].as_array().is_some_and(|items| {
            items.len() == 1
                && items[0]["urn"] == "soundcloud:tracks:102"
                && items[0]["queue_index"] == 0
        })
    })
    .await;

    fixture
        .rpc(
            &cookie,
            "ui.home_play_station_row",
            json!({ "station": "sameVibe", "urn": "soundcloud:tracks:202" }),
        )
        .await;
    wait_slice(&fixture, "sameVibe queue", sc_player::QUEUE_KEY, |q| {
        q["tracks"] == json!(["soundcloud:tracks:201", "soundcloud:tracks:202"])
            && q["index"] == 1
            && q["context"].is_null()
    })
    .await;

    fixture
        .rpc(
            &cookie,
            "ui.home_play_station_row",
            json!({ "station": "adjacent", "urn": "soundcloud:tracks:301", "artist_id": "31" }),
        )
        .await;
    wait_slice(
        &fixture,
        "artist plays every track",
        sc_player::QUEUE_KEY,
        |q| {
            q["tracks"]
                == json!([
                    "soundcloud:tracks:301",
                    "soundcloud:tracks:310",
                    "soundcloud:tracks:311"
                ])
                && q["context"].is_null()
        },
    )
    .await;

    fixture
        .rpc(
            &cookie,
            "settings.desktop_patch",
            json!({ "home_shelf_tab": "history" }),
        )
        .await;
    wait_slice(&fixture, "history deduped", UI_HOME_SHELF_KEY, |s| {
        s["tab"] == "history"
            && s["items"].as_array().is_some_and(|items| {
                items.len() == 2
                    && items[0]["urn"] == "soundcloud:tracks:501"
                    && items[1]["urn"] == "soundcloud:tracks:502"
            })
    })
    .await;

    fixture
        .rpc(
            &cookie,
            "ui.home_play_shelf",
            json!({ "shelf": "history", "urn": "soundcloud:tracks:502" }),
        )
        .await;
    wait_slice(
        &fixture,
        "history plays in order",
        sc_player::QUEUE_KEY,
        |q| {
            q["tracks"] == json!(["soundcloud:tracks:501", "soundcloud:tracks:502"])
                && q["index"] == 1
        },
    )
    .await;

    fixture
        .rpc(
            &cookie,
            "settings.desktop_patch",
            json!({ "home_shelf_tab": "releases" }),
        )
        .await;
    wait_slice(&fixture, "releases locked", UI_HOME_SHELF_KEY, |s| {
        s["tab"] == "releases" && s["locked"] == true
    })
    .await;

    fixture
        .rpc(&cookie, "ui.home_mount", json!({ "mounted": false }))
        .await;
    drop(api);
}
