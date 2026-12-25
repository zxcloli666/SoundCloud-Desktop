use crate::common;

use std::time::Duration;

use common::eventually;
use sc_api::testing::{Hit, Reply, Server, endpoints};
use sc_app::Change;
use scd_host::{LYRICS_SPLIT_MAX, LYRICS_SPLIT_MIN, UI_LYRICS_PANEL_KEY};
use serde_json::{Value, json};

const TRACK_1: &str = "soundcloud:tracks:301";
const TRACK_2: &str = "soundcloud:tracks:302";

const ENHANCED_LRC: &str = "\
[00:00.50]<00:00.50>Neon <00:01.20>rain <00:02.00>falls<00:03.00>\n\
[00:05.00]<00:05.00>Silver <00:06.00>lane<00:07.00>";

fn lyrics_answer(hit: &Hit) -> Reply {
    let path = hit.path.split('?').next().unwrap_or(&hit.path);
    match (hit.method.as_str(), path) {
        ("GET", "/me") => Reply::json(200, common::USER),
        ("GET", "/me/subscription") => Reply::json(200, r#"{"premium":true}"#),
        ("GET", p) if p.starts_with("/lyrics/") => Reply::json(
            200,
            &json!({
                "status": "found",
                "source": "lrclib",
                "syncedLrc": ENHANCED_LRC,
                "plainText": Value::Null,
                "language": "en"
            })
            .to_string(),
        ),
        ("GET", p) if p.starts_with("/tracks/") && p.ends_with("/comments") => Reply::json(
            200,
            &json!({
                "collection": [
                    {
                        "id": 9001,
                        "urn": "soundcloud:comments:9001",
                        "body": "Great intro",
                        "created_at": "2026-11-26T18:30:00Z",
                        "timestamp": 12000,
                        "track_id": 301,
                        "user": {
                            "id": 21,
                            "urn": "soundcloud:users:21",
                            "username": "Mira",
                            "avatar_url": "https://i1.sndcdn.com/artworks-1-large.jpg"
                        }
                    }
                ],
                "has_more": false,
                "total": 1
            })
            .to_string(),
        ),
        ("GET", p) if p.starts_with("/tracks/") && p.ends_with("/stream") => common::answer(hit),
        ("GET", "/audio/1") => common::answer(hit),
        _ => Reply::json(200, "{}"),
    }
}

fn seed_track(id: u64, title: &str) -> Value {
    json!({
        "id": id,
        "urn": format!("soundcloud:tracks:{id}"),
        "title": title,
        "duration": 180_000,
        "artwork_url": "https://i1.sndcdn.com/artworks-1-large.jpg",
        "user": {
            "id": 11,
            "urn": "soundcloud:users:11",
            "username": "Kavinsky"
        }
    })
}

async fn wait_panel(
    fixture: &common::Fixture,
    label: &str,
    pred: impl Fn(&Value) -> bool + Copy,
) -> Value {
    eventually(label, || {
        let store = fixture.host.app().store().clone();
        async move {
            store
                .get(UI_LYRICS_PANEL_KEY)
                .is_some_and(|v| pred(&v.value))
        }
    })
    .await;
    (*fixture
        .host
        .app()
        .store()
        .get(UI_LYRICS_PANEL_KEY)
        .unwrap()
        .value)
        .clone()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn lyrics_panel_opens_switches_tabs_clamps_split_and_watches_lyrics() {
    let api = Server::start(lyrics_answer).await;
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
                .is_some_and(|v| v.value["validated"] == true)
        }
    })
    .await;

    let tracks = vec![seed_track(301, "Nightcall"), seed_track(302, "Acid Rain")];
    fixture
        .rpc(
            &cookie,
            "player.play",
            json!({ "track": tracks[0], "queue": tracks }),
        )
        .await;
    eventually("track playing", || {
        let store = fixture.host.app().store().clone();
        async move {
            store
                .get("player.now")
                .is_some_and(|v| v.value["track"] == TRACK_1)
        }
    })
    .await;

    let opened = fixture
        .rpc(
            &cookie,
            "ui.lyrics_open_panel",
            json!({ "right_panel_open": false }),
        )
        .await;
    assert_eq!(opened["open"], true);
    assert_eq!(opened["right_panel_open"], false);
    assert_eq!(opened["urn"], TRACK_1);

    eventually("lyrics entry loaded for active track", || {
        let store = fixture.host.app().store().clone();
        async move {
            store.get(&format!("lyrics:{TRACK_1}")).is_some_and(|v| {
                v.value["status"] == "synced" && v.value["lines"][0]["words"] == true
            })
        }
    })
    .await;

    let comments = fixture
        .rpc(&cookie, "ui.lyrics_set_tab", json!({ "tab": "comments" }))
        .await;
    assert_eq!(comments["tab"], "comments");
    assert_eq!(comments["right_panel_open"], true);

    eventually("timed comments timeline populated", || {
        let store = fixture.host.app().store().clone();
        async move {
            store.get("lyrics.comments").is_some_and(|v| {
                v.value["track"] == TRACK_1
                    && v.value["items"]
                        .as_array()
                        .is_some_and(|arr| !arr.is_empty())
            })
        }
    })
    .await;

    let low = fixture
        .rpc(&cookie, "ui.lyrics_set_split", json!({ "ratio": 0.1 }))
        .await;
    assert_eq!(low["split_ratio"].as_f64().unwrap(), LYRICS_SPLIT_MIN);

    let high = fixture
        .rpc(&cookie, "ui.lyrics_set_split", json!({ "ratio": 0.95 }))
        .await;
    assert_eq!(high["split_ratio"].as_f64().unwrap(), LYRICS_SPLIT_MAX);

    let toggled = fixture
        .rpc(&cookie, "ui.lyrics_toggle_right", json!(null))
        .await;
    assert_eq!(toggled["right_panel_open"], false);

    fixture.rpc(&cookie, "player.next", json!(null)).await;
    let switched = wait_panel(&fixture, "panel tracks next song", |v| v["urn"] == TRACK_2).await;
    assert_eq!(switched["open"], true);

    fixture
        .rpc(&cookie, "ui.set_lyrics_open", json!({ "open": false }))
        .await;
    let closed_view = wait_panel(&fixture, "panel closed", |v| v["open"] == false).await;
    assert_eq!(closed_view["open"], false);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn lyrics_panel_hidden_skips_slices_and_catches_up_on_show() {
    let api = Server::start(lyrics_answer).await;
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
                .is_some_and(|v| v.value["validated"] == true)
        }
    })
    .await;
    let app = fixture.host.app().clone();
    let store = app.store().clone();

    let tracks = vec![seed_track(301, "Nightcall"), seed_track(302, "Acid Rain")];
    fixture
        .rpc(
            &cookie,
            "player.play",
            json!({ "track": tracks[0], "queue": tracks }),
        )
        .await;
    fixture
        .rpc(&cookie, "ui.set_lyrics_open", json!({ "open": true }))
        .await;
    wait_panel(&fixture, "panel open", |v| {
        v["open"] == true && v["urn"] == TRACK_1
    })
    .await;

    fixture.host.set_surface("main", false);
    eventually("hidden", || {
        let a = app.clone();
        async move { !a.drawing() }
    })
    .await;
    tokio::time::sleep(Duration::from_millis(40)).await;

    let mut rx = store.bus().subscribe();
    let published = |rx: &mut tokio::sync::broadcast::Receiver<Change>| -> Vec<Value> {
        let mut out = Vec::new();
        while let Ok(msg) = rx.try_recv() {
            if let Change::Slice(s) = msg
                && s.key.as_ref() == UI_LYRICS_PANEL_KEY
            {
                out.push((*s.value).clone());
            }
        }
        out
    };

    fixture.rpc(&cookie, "player.next", json!(null)).await;
    eventually("next track in player.now", || {
        let s = store.clone();
        async move {
            s.get("player.now")
                .is_some_and(|v| v.value["track"] == TRACK_2)
        }
    })
    .await;
    tokio::time::sleep(Duration::from_millis(60)).await;
    assert!(published(&mut rx).is_empty());

    fixture.host.set_surface("main", true);
    let shown = wait_panel(&fixture, "panel caught up on show", |v| v["urn"] == TRACK_2).await;
    assert_eq!(shown["open"], true);
    let updates = published(&mut rx);
    assert!(!updates.is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn lyrics_sync_dialog_and_align_missing_model_flow() {
    let api = Server::start(lyrics_answer).await;
    let closed = Server::closed().await;
    let api_base = api.base.clone();
    let fixture = common::start_custom(common::legacy_files, move |setup| {
        setup.api = endpoints(&api_base, &api_base, &closed);
        setup.bases = common::bases(&api_base);
    })
    .await;
    let cookie = fixture.login().await;
    let store = fixture.host.app().store().clone();

    let model = store
        .get(scd_lyrics_align::MODEL_KEY)
        .expect("lyrics_align.model slice registered");
    assert_eq!(model.value["state"], "missing");

    let track = seed_track(301, "Nightcall");
    fixture
        .rpc(
            &cookie,
            "player.play",
            json!({ "track": track, "queue": [track] }),
        )
        .await;
    let opened = fixture
        .rpc(&cookie, "ui.lyrics_sync_open", json!({ "urn": TRACK_1 }))
        .await;
    assert_eq!(opened["open"], true);
    assert_eq!(opened["urn"], TRACK_1);
    assert_eq!(opened["title"], "Nightcall");
    assert_eq!(opened["artist"], "Kavinsky");

    let closed_view = fixture
        .rpc(&cookie, "ui.lyrics_sync_close", json!(null))
        .await;
    assert_eq!(closed_view["open"], false);

    fixture
        .rpc(&cookie, "lyrics_align.observe", json!({ "urn": TRACK_1 }))
        .await;
    fixture
        .rpc(&cookie, "lyrics_align.start", json!({ "urn": TRACK_1 }))
        .await;
    eventually("missing model error recorded in lyrics_align.jobs", || {
        let s = store.clone();
        async move {
            s.get(scd_lyrics_align::JOBS_KEY).is_some_and(|v| {
                v.value["last_error"]["urn"] == TRACK_1
                    && v.value["last_error"]["kind"] == "model_missing"
            })
        }
    })
    .await;
    fixture
        .rpc(&cookie, "lyrics_align.cancel", json!({ "urn": TRACK_1 }))
        .await;
}
