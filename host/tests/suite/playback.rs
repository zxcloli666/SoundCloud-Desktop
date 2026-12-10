use crate::common;

use common::{next_slice, slice, subscribe};
use serde_json::{Value, json};

const URN: &str = "soundcloud:tracks:1";

fn track() -> Value {
    json!({
        "id": 1,
        "urn": URN,
        "title": "fixture track",
        "duration": 2016,
        "user": { "id": 7, "urn": "soundcloud:users:7", "username": "fixture" },
    })
}

async fn until(socket: &mut common::Socket, key: &str, done: impl Fn(&Value) -> bool) -> Value {
    loop {
        let value = next_slice(socket, key).await;
        if done(&value) {
            return value;
        }
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_track_played_over_rpc_loads_through_the_cache_and_the_clock_runs_on_the_socket() {
    let fixture = common::start().await;
    let cookie = fixture.login().await;
    let mut socket = fixture.socket(&cookie).await;
    let snapshot = subscribe(&mut socket, &["player.deck", "player.clock"]).await;
    assert_eq!(slice(&snapshot, "player.deck")["file"], Value::Null);

    fixture
        .rpc(&cookie, "player.play", json!({ "track": track() }))
        .await;
    let deck = until(&mut socket, "player.deck", |deck| deck["loading"] == false).await;
    assert_eq!(deck["file"], URN);
    assert_eq!(deck["copy"], false);
    until(&mut socket, "player.clock", |clock| {
        clock["playing"] == true
    })
    .await;
    let cached = fixture
        .rpc(&cookie, "cache.is_cached", json!({ "urn": URN }))
        .await;
    assert_eq!(cached, true);
    let mut other = fixture.socket(&cookie).await;
    let snapshot = subscribe(&mut other, &["player.now"]).await;
    let now = slice(&snapshot, "player.now");
    assert_eq!(now["track"], URN);
    assert_eq!(now["playing"], true);
    assert_eq!(now["quality"], "hq");

    fixture.rpc(&cookie, "player.pause", json!(null)).await;
    until(&mut socket, "player.clock", |clock| {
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

    fixture
        .rpc(&cookie, "player.play", json!({ "track": track() }))
        .await;
    let entry = until(&mut socket, &family, |track| track.is_object()).await;
    assert_eq!(entry["title"], "fixture track");
}
