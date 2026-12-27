use std::collections::HashMap;
use std::time::Duration;

use crate::common;

use common::{next, slice, subscribe};
use serde_json::{Value, json};

const URN: &str = "soundcloud:tracks:1";
const WAIT: Duration = Duration::from_secs(30);

fn track() -> Value {
    json!({
        "id": 1,
        "urn": URN,
        "title": "fixture track",
        "duration": 2016,
        "user": { "id": 7, "urn": "soundcloud:users:7", "username": "fixture" },
    })
}

struct SocketState {
    slices: HashMap<String, Value>,
}

impl SocketState {
    fn from_snapshot(snapshot: &Value) -> Self {
        let mut slices = HashMap::new();
        if let Some(items) = snapshot["slices"].as_array() {
            for item in items {
                if let Some(key) = item["key"].as_str() {
                    slices.insert(key.to_owned(), item["value"].clone());
                }
            }
        }
        Self { slices }
    }

    async fn until(
        &mut self,
        socket: &mut common::Socket,
        key: &str,
        done: impl Fn(&Value) -> bool,
    ) -> Value {
        if let Some(value) = self.slices.get(key)
            && done(value)
        {
            return value.clone();
        }
        tokio::time::timeout(WAIT, async {
            loop {
                let message = next(socket).await;
                if message["type"] == "slice"
                    && let Some(msg_key) = message["key"].as_str()
                {
                    let value = message["value"].clone();
                    let matched = msg_key == key && done(&value);
                    self.slices.insert(msg_key.to_owned(), value.clone());
                    if matched {
                        return value;
                    }
                }
            }
        })
        .await
        .unwrap_or_else(|_| {
            panic!(
                "slice {key} never matched, last: {:?}",
                self.slices.get(key)
            )
        })
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_track_played_over_rpc_loads_through_the_cache_and_the_clock_runs_on_the_socket() {
    let fixture = common::start().await;
    let cookie = fixture.login().await;
    let mut socket = fixture.socket(&cookie).await;
    let snapshot = subscribe(&mut socket, &["player.deck", "player.clock"]).await;
    assert_eq!(slice(&snapshot, "player.deck")["file"], Value::Null);
    let mut state = SocketState::from_snapshot(&snapshot);

    fixture
        .rpc(&cookie, "player.play", json!({ "track": track() }))
        .await;
    let deck = state
        .until(&mut socket, "player.deck", |deck| {
            deck["file"] == URN && deck["loading"] == false
        })
        .await;
    assert_eq!(deck["file"], URN);
    assert_eq!(deck["copy"], false);
    state
        .until(&mut socket, "player.clock", |clock| {
            clock["playing"] == true
        })
        .await;
    common::eventually("the track cached", async || {
        fixture
            .rpc(&cookie, "cache.is_cached", json!({ "urn": URN }))
            .await
            == true
    })
    .await;
    let mut other = fixture.socket(&cookie).await;
    let snapshot = subscribe(&mut other, &["player.now"]).await;
    let now = slice(&snapshot, "player.now");
    assert_eq!(now["track"], URN);
    assert_eq!(now["playing"], true);
    assert_eq!(now["quality"], "hq");

    fixture.rpc(&cookie, "player.pause", json!(null)).await;
    state
        .until(&mut socket, "player.clock", |clock| {
            clock["playing"] == false
        })
        .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_library_and_the_sound_answer_and_the_track_family_follows_the_queue() {
    let fixture = common::start().await;
    let cookie = fixture.login().await;
    let mut socket = fixture.socket(&cookie).await;
    let family = format!("track:{URN}");
    let snapshot = subscribe(
        &mut socket,
        &["library.counts", "library.blocked", "sound.eq", &family],
    )
    .await;
    assert!(slice(&snapshot, "library.counts").is_object());
    assert_eq!(slice(&snapshot, "library.blocked"), &json!([]));
    assert!(slice(&snapshot, "sound.eq").is_object());
    let mut state = SocketState::from_snapshot(&snapshot);

    fixture
        .rpc(&cookie, "player.play", json!({ "track": track() }))
        .await;
    let entry = state
        .until(&mut socket, &family, |track| track.is_object())
        .await;
    assert_eq!(entry["title"], "fixture track");
}
