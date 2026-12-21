use crate::common;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use common::{next_slice, subscribe};
use sc_api::testing::{Hit, Reply, Server};
use serde_json::{Value, json};

const TRACK_URN: &str = "soundcloud:tracks:42";
const WAVE_PNG: &str = "https://wave.sndcdn.com/nightcall.png";
const WAVE_JSON: &str = "https://wave.sndcdn.com/nightcall.json";

fn waveform_payload() -> String {
    let samples: Vec<u32> = (0..260).map(|i| 20 + ((i * 19) % 110)).collect();
    json!({
        "width": 1800,
        "height": 140,
        "samples": samples,
    })
    .to_string()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn waveform_bars_answers_over_http_for_fixture_track_and_caches() {
    let wave_hits = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&wave_hits);
    let wave_server = Server::start(move |hit: &Hit| {
        if let Some(target) = hit.header("x-target")
            && let Ok(bytes) = BASE64.decode(target.as_bytes())
            && String::from_utf8(bytes).as_deref() == Ok(WAVE_JSON)
        {
            counter.fetch_add(1, Ordering::SeqCst);
            return Reply::json(200, &waveform_payload());
        }
        Reply::json(404, "{}")
    })
    .await;

    let upstream = wave_server.base.clone();
    let fixture = common::start_custom(
        |_| {},
        move |setup| {
            setup.images_upstream = upstream;
        },
    )
    .await;

    let cookie = fixture.login().await;
    let mut socket = fixture.socket(&cookie).await;
    let entity_key = format!("track:{TRACK_URN}");
    let _ = subscribe(&mut socket, &[&entity_key]).await;

    fixture
        .rpc(
            &cookie,
            "player.play",
            json!({
                "track": {
                    "id": 42,
                    "urn": TRACK_URN,
                    "title": "Kavinsky - Nightcall",
                    "duration": 258000,
                    "waveform_url": WAVE_PNG,
                    "user": { "id": 7, "urn": "soundcloud:users:7", "username": "Kavinsky" },
                },
                "queue": [],
            }),
        )
        .await;

    let entity = loop {
        let value = next_slice(&mut socket, &entity_key).await;
        if value.is_object() {
            break value;
        }
    };
    assert_eq!(entity["display"]["title"], "Nightcall");
    assert_eq!(entity["display"]["artist_line"], "Kavinsky");

    let answer = fixture
        .rpc(
            &cookie,
            "waveform.bars",
            json!({ "urn": TRACK_URN, "count": 52 }),
        )
        .await;
    let bars = answer["bars"].as_array().expect("bars array");
    assert_eq!(bars.len(), 52);
    for bar in bars {
        let v = bar.as_f64().expect("bar number");
        assert!((0.0..=1.0).contains(&v), "bar out of range: {v}");
    }
    assert_eq!(wave_hits.load(Ordering::SeqCst), 1);

    let cached: Value = fixture
        .rpc(
            &cookie,
            "waveform.bars",
            json!({ "url": WAVE_PNG, "count": 24 }),
        )
        .await;
    assert_eq!(cached["bars"].as_array().unwrap().len(), 24);
    assert_eq!(wave_hits.load(Ordering::SeqCst), 1);
}
