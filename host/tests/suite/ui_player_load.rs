use crate::common;

use common::{Fixture, eventually, next_slice, slice, subscribe};
use sc_api::testing::{Gate, Hit, Server, endpoints};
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

async fn held_audio(gate: &Gate) -> (Fixture, Server) {
    let held = gate.clone();
    let api = Server::start(move |hit: &Hit| match hit.path.split('?').next() {
        Some("/audio/1") => common::answer(hit).until(&held),
        _ => common::answer(hit),
    })
    .await;
    let status = Server::closed().await;
    let base = api.base.clone();
    let fixture = common::start_custom(
        |_| {},
        move |setup| {
            setup.api = endpoints(&base, &base, &status);
            setup.bases = common::bases(&base);
        },
    )
    .await;
    (fixture, api)
}

async fn until_percent(socket: &mut common::Socket, wanted: Value) {
    while next_slice(socket, "ui.player_load").await["percent"] != wanted {}
}

fn read(fixture: &Fixture, key: &str) -> Value {
    fixture
        .host
        .app()
        .store()
        .get(key)
        .map(|slice| Value::clone(&slice.value))
        .unwrap_or(Value::Null)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_bar_gets_a_load_percent_only_while_the_track_downloads() {
    let gate = Gate::closed();
    let (fixture, _api) = held_audio(&gate).await;
    let cookie = fixture.login().await;
    let mut socket = fixture.socket(&cookie).await;
    let snapshot = subscribe(&mut socket, &["ui.player_load"]).await;
    assert_eq!(
        slice(&snapshot, "ui.player_load"),
        &json!({ "percent": null })
    );

    fixture
        .rpc(&cookie, "player.play", json!({ "track": track() }))
        .await;
    until_percent(&mut socket, json!(0)).await;
    let deck = read(&fixture, "player.deck");
    assert_eq!(deck["loading"], true);
    assert_eq!(deck["file"], URN);

    for _ in 0..8 {
        gate.open();
    }
    until_percent(&mut socket, Value::Null).await;
    eventually("the track loaded", async || {
        let deck = read(&fixture, "player.deck");
        deck["loading"] == false && deck["file"] == URN
    })
    .await;
    eventually("the track cached", async || {
        fixture
            .rpc(&cookie, "cache.is_cached", json!({ "urn": URN }))
            .await
            == true
    })
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_cancel_button_drops_the_load_and_play_loads_the_track_again() {
    let gate = Gate::closed();
    let (fixture, _api) = held_audio(&gate).await;
    let cookie = fixture.login().await;
    let mut socket = fixture.socket(&cookie).await;
    subscribe(&mut socket, &["ui.player_load"]).await;
    fixture
        .rpc(&cookie, "player.play", json!({ "track": track() }))
        .await;
    until_percent(&mut socket, json!(0)).await;

    fixture
        .rpc(&cookie, "player.cancel_load", json!(null))
        .await;
    until_percent(&mut socket, Value::Null).await;
    eventually("the player pauses", async || {
        read(&fixture, "player.now")["playing"] == false
    })
    .await;
    let deck = read(&fixture, "player.deck");
    assert_eq!(deck["loading"], false);
    assert_eq!(deck["file"], URN);

    for _ in 0..8 {
        gate.open();
    }
    tokio::time::sleep(std::time::Duration::from_millis(150)).await;
    assert_eq!(read(&fixture, "player.now")["playing"], false);
    assert_eq!(read(&fixture, "player.clock")["playing"], false);
    assert_eq!(read(&fixture, "ui.player_load")["percent"], Value::Null);

    fixture.rpc(&cookie, "player.resume", json!(null)).await;
    eventually("the track plays again", async || {
        read(&fixture, "player.clock")["playing"] == true
    })
    .await;
    assert_eq!(read(&fixture, "player.deck")["loading"], false);
}
