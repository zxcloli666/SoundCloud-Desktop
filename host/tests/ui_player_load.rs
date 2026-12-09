mod common;

use common::{eventually, next_slice, slice, subscribe};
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

async fn until_percent(socket: &mut common::Socket, wanted: Value) {
    while next_slice(socket, "ui.player_load").await["percent"] != wanted {}
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_bar_gets_a_load_percent_only_while_the_track_downloads() {
    let gate = Gate::closed();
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
    let store = fixture.host.app().store().clone();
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
    let deck = store.get("player.deck").unwrap().value;
    assert_eq!(deck["loading"], true);
    assert_eq!(deck["file"], URN);

    gate.open();
    until_percent(&mut socket, Value::Null).await;
    eventually("the track loaded", async || {
        store
            .get("player.deck")
            .is_some_and(|deck| deck.value["loading"] == false && deck.value["file"] == URN)
    })
    .await;
    let cached = fixture
        .rpc(&cookie, "cache.is_cached", json!({ "urn": URN }))
        .await;
    assert_eq!(cached, true);
}
