use crate::common;

use std::time::{Duration, Instant};

use common::eventually;
use sc_api::testing::{Hit, Reply, Server, endpoints};
use scd_host::UI_MOMENTS_KEY;
use serde_json::{Value, json};

const STORAGE_501: &str = "/soundcloud_tracks_501.m4a";
const STREAM_501: &str = "/tracks/soundcloud%3Atracks%3A501/stream";

fn stored_track(id: u64) -> Value {
    let urn = format!("soundcloud:tracks:{id}");
    json!({
        "id": id,
        "urn": urn,
        "track": {
            "id": id,
            "urn": urn,
            "title": format!("Stored Moment {id}"),
            "duration": 12_000,
            "highlight": { "startMs": 1_000, "lengthMs": 8_000 },
            "user": { "id": 11, "urn": "soundcloud:users:11", "username": "Kavinsky" },
            "_scd_meta": {
                "storage_state": "ok",
                "storage_quality": "hq",
                "index_state": "indexed",
                "enrich_state": "done"
            }
        }
    })
}

fn audio() -> Reply {
    common::answer(&Hit {
        method: "GET".to_owned(),
        path: "/audio/1".to_owned(),
        headers: Vec::new(),
        body: String::new(),
    })
}

fn stored_answer(hit: &Hit) -> Reply {
    let path = hit.path.split('?').next().unwrap_or(&hit.path);
    match path {
        "/me" => Reply::json(200, common::USER),
        "/me/subscription" => Reply::json(200, r#"{"premium":false}"#),
        "/recommendations/wave" => {
            let body = json!({ "tracks": [stored_track(501), stored_track(502)], "cursor": "" });
            Reply::json(200, &body.to_string())
        }
        STORAGE_501 => audio(),
        p if p.starts_with("/tracks/") && p.ends_with("/stream") => {
            common::answer(hit).after(Duration::from_secs(20))
        }
        "/audio/1" => audio(),
        _ => Reply::json(200, "{}"),
    }
}

async fn boot(api: &Server) -> (common::Fixture, String) {
    let closed = Server::closed().await;
    let api_base = api.base.clone();
    let fixture = common::start_custom(common::legacy_files, move |setup| {
        setup.api = endpoints(&api_base, &api_base, &closed);
        setup.bases = common::bases(&api_base);
    })
    .await;
    let cookie = fixture.login().await;
    eventually("auth", || {
        let store = fixture.host.app().store().clone();
        async move {
            store
                .get(sc_auth::SLICE_KEY)
                .is_some_and(|v| v.value["validated"] == true)
        }
    })
    .await;
    (fixture, cookie)
}

fn slice(fixture: &common::Fixture, key: &str) -> Value {
    fixture
        .host
        .app()
        .store()
        .get(key)
        .map(|s| (*s.value).clone())
        .unwrap_or(Value::Null)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn moment_preview_asks_storage_at_the_stored_quality() {
    let api = Server::start(stored_answer).await;
    let (fixture, cookie) = boot(&api).await;
    let started = Instant::now();
    fixture
        .rpc(&cookie, "ui.moments_mount", json!({ "mounted": true }))
        .await;

    let mut storage_at = None;
    while started.elapsed() < Duration::from_secs(5) {
        if api.count(STORAGE_501) > 0 {
            storage_at = Some(started.elapsed());
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    let stream_hits = api.count(STREAM_501);
    eprintln!("storage asked after {storage_at:?}, stream asked {stream_hits} times");
    assert!(
        storage_at.is_some(),
        "the hq copy in storage was not asked within 5 s (stream asked {stream_hits} times)"
    );
    assert_eq!(stream_hits, 0, "storage holds hq, the stream is not needed");

    fixture
        .rpc(&cookie, "ui.moments_mount", json!({ "mounted": false }))
        .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn listen_full_keeps_moments_mounted_and_stops_the_preview() {
    let api = Server::start(stored_answer).await;
    let (fixture, cookie) = boot(&api).await;
    fixture
        .rpc(&cookie, "ui.moments_mount", json!({ "mounted": true }))
        .await;
    eventually("moment preview playing", || {
        let store = fixture.host.app().store().clone();
        async move {
            store.get("player.preview").is_some_and(|p| {
                p.value["phase"] == "playing"
                    && p.value["kind"] == "moment"
                    && p.value["urn"] == "soundcloud:tracks:501"
            })
        }
    })
    .await;

    let started = fixture
        .rpc(
            &cookie,
            "ui.moments_listen_full",
            json!({ "urn": "soundcloud:tracks:501" }),
        )
        .await;
    assert_eq!(started, true);
    eventually("main player owns the track", || {
        let store = fixture.host.app().store().clone();
        async move {
            store.get("player.now").is_some_and(|n| {
                n.value["track"] == "soundcloud:tracks:501" && n.value["playing"] == true
            })
        }
    })
    .await;
    tokio::time::sleep(Duration::from_millis(1500)).await;

    let moments = slice(&fixture, UI_MOMENTS_KEY);
    assert_eq!(moments["status"], "ready");
    assert_eq!(moments["index"], 0);
    assert_eq!(moments["total"], 2);
    assert_eq!(moments["current"]["urn"], "soundcloud:tracks:501");
    assert_eq!(moments["current"]["handed"], true);
    assert_eq!(moments["next"]["urn"], "soundcloud:tracks:502");
    let preview = slice(&fixture, "player.preview");
    assert_ne!(
        preview["phase"], "playing",
        "the moment preview must not play next to the full track: {preview}"
    );
    let now = slice(&fixture, "player.now");
    assert_eq!(now["track"], "soundcloud:tracks:501");
    assert_eq!(now["playing"], true);

    assert_eq!(
        fixture
            .rpc(&cookie, "ui.moments_step", json!({ "delta": 1 }))
            .await,
        true
    );
    let stepped = eventually("next moment after the hand-off", || {
        let store = fixture.host.app().store().clone();
        async move {
            store
                .get(UI_MOMENTS_KEY)
                .is_some_and(|m| m.value["current"]["urn"] == "soundcloud:tracks:502")
        }
    });
    stepped.await;
    assert_eq!(slice(&fixture, UI_MOMENTS_KEY)["current"]["handed"], false);

    fixture
        .rpc(&cookie, "ui.moments_mount", json!({ "mounted": false }))
        .await;
}
