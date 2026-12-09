mod common;

use std::time::{Duration, Instant};

use common::eventually;
use sc_api::testing::{Hit, Reply, Server, endpoints};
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
