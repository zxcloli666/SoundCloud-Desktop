use crate::common;

use std::sync::{Arc, Mutex};

use common::{eventually, wait_slice};
use sc_api::testing::{Reply, Server, endpoints};
use sc_cache::{Cache, PlaybackQuality};
use scd_host::{UI_HOME_SHELF_KEY, UI_HOME_WAVE_KEY};
use serde_json::{Value, json};

fn ascii_wav() -> String {
    let samples: u32 = 16_400;
    let mut bytes = b"RIFF".to_vec();
    bytes.extend((36 + samples).to_le_bytes());
    bytes.extend(b"WAVEfmt ");
    bytes.extend(16u32.to_le_bytes());
    bytes.extend(1u16.to_le_bytes());
    bytes.extend(1u16.to_le_bytes());
    bytes.extend(8000u32.to_le_bytes());
    bytes.extend(8000u32.to_le_bytes());
    bytes.extend(1u16.to_le_bytes());
    bytes.extend(8u16.to_le_bytes());
    bytes.extend(b"data");
    bytes.extend(samples.to_le_bytes());
    bytes.resize(bytes.len() + samples as usize, b'@');
    String::from_utf8(bytes).unwrap()
}

fn track(id: u64, title: &str, artist: &str) -> Value {
    json!({
        "id": id,
        "urn": format!("soundcloud:tracks:{id}"),
        "title": title,
        "duration": 200_000,
        "user": { "id": 11, "urn": "soundcloud:users:11", "username": artist },
        "scd_meta": { "storage_quality": "hq" }
    })
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn stream_quality_controls_requested_tier_and_upgrades_cached_track() {
    let seen_streams = Arc::new(Mutex::new(Vec::<String>::new()));
    let hits = Arc::clone(&seen_streams);
    let api = Server::start(move |hit| {
        let path = hit.path.split('?').next().unwrap_or("");
        if path == "/me" {
            return Reply::json(200, common::USER);
        }
        if path == "/me/subscription" {
            return Reply::json(200, r#"{"premium":true}"#);
        }
        if path.starts_with("/tracks/") && path.ends_with("/stream") {
            hits.lock().unwrap().push(hit.path.clone());
            let q = if hit.path.contains("quality=sq") {
                "sq"
            } else if hit.path.contains("quality=uq") {
                "uq"
            } else {
                "hq"
            };
            return Reply::json(307, "").header("location", &format!("/audio/{q}"));
        }
        if let Some(q) = path.strip_prefix("/audio/") {
            return Reply::json(200, &ascii_wav()).header("x-audio-quality", q);
        }
        Reply::json(404, "{}")
    })
    .await;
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

    let cache = fixture.host.app().state::<Cache>().clone();
    fixture
        .rpc(&cookie, "settings.patch", json!({ "stream_quality": "sq" }))
        .await;
    eventually("cache pref follows sq", || {
        let cache = cache.clone();
        async move { cache.requested_quality() == PlaybackQuality::Sq }
    })
    .await;
    let t1 = track(601, "Tier Track", "Kavinsky");
    fixture
        .rpc(&cookie, "player.play", json!({ "track": t1 }))
        .await;
    wait_slice(&fixture, "played at sq", sc_player::NOW_KEY, |v| {
        v["track"] == "soundcloud:tracks:601" && v["quality"] == "sq"
    })
    .await;
    assert!(
        seen_streams
            .lock()
            .unwrap()
            .iter()
            .any(|p| p.contains("quality=sq")),
        "{:?}",
        seen_streams.lock().unwrap()
    );

    fixture
        .rpc(&cookie, "settings.patch", json!({ "stream_quality": "hq" }))
        .await;
    eventually("cache pref follows hq", || {
        let cache = cache.clone();
        async move { cache.requested_quality() == PlaybackQuality::Hq }
    })
    .await;
    let t2 = track(602, "Second Track", "Kavinsky");
    fixture
        .rpc(&cookie, "player.play", json!({ "track": t2 }))
        .await;
    wait_slice(&fixture, "t2 played at hq", sc_player::NOW_KEY, |v| {
        v["track"] == "soundcloud:tracks:602" && v["quality"] == "hq"
    })
    .await;

    fixture
        .rpc(&cookie, "player.play", json!({ "track": t1 }))
        .await;
    eventually("cached track upgraded to hq", || {
        let cache = cache.clone();
        let hits = Arc::clone(&seen_streams);
        async move {
            hits.lock()
                .unwrap()
                .iter()
                .any(|p| p.contains("601") && p.contains("quality=hq"))
                && cache.is_cached("soundcloud:tracks:601")
        }
    })
    .await;
    drop(api);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn soundwave_hide_liked_excludes_liked_tracks_from_wave() {
    let api = Server::start(|hit| {
        let path = hit.path.split('?').next().unwrap_or("");
        match path {
            "/me" => Reply::json(200, common::USER),
            "/me/subscription" => Reply::json(200, r#"{"premium":false}"#),
            "/me/likes/tracks" => Reply::json(
                200,
                &json!({ "collection": [track(701, "Liked Track", "A")], "has_more": false })
                    .to_string(),
            ),
            "/recommendations" => Reply::json(
                200,
                &json!({
                    "clusters": [{
                        "id": "wave",
                        "track_ids": [701, 702],
                        "tracks": [track(701, "Liked Track", "A"), track(702, "Fresh Track", "B")]
                    }]
                })
                .to_string(),
            ),
            _ => Reply::json(200, "{}"),
        }
    })
    .await;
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
    wait_slice(&fixture, "wave has both tracks", UI_HOME_WAVE_KEY, |v| {
        v["rows"].as_array().is_some_and(|r| r.len() == 2)
    })
    .await;
    wait_slice(&fixture, "likes marked", UI_HOME_SHELF_KEY, |v| {
        v["items"].as_array().is_some_and(|a| a.len() == 1)
    })
    .await;

    fixture
        .rpc(
            &cookie,
            "settings.patch",
            json!({ "soundwave_hide_liked": true }),
        )
        .await;
    wait_slice(
        &fixture,
        "liked track hidden from wave",
        UI_HOME_WAVE_KEY,
        |v| {
            v["rows"]
                .as_array()
                .is_some_and(|r| r.len() == 1 && r[0]["urn"] == "soundcloud:tracks:702")
        },
    )
    .await;

    fixture
        .rpc(
            &cookie,
            "settings.patch",
            json!({ "soundwave_hide_liked": false }),
        )
        .await;
    wait_slice(
        &fixture,
        "liked track restored in wave",
        UI_HOME_WAVE_KEY,
        |v| v["rows"].as_array().is_some_and(|r| r.len() == 2),
    )
    .await;
    drop(api);
}
