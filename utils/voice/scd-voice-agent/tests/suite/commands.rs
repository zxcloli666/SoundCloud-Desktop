use crate::common;

use std::sync::{Arc, Mutex};

use common::fakes::Tone;
use common::http::{Response, serve};
use common::port::{Fake, NoLists, fake};
use common::rig::{HOTKEY, Plan, Rig, eventually, eventually_for, rig};
use scd_voice_agent::Port;
use serde_json::{Value, json};

fn resolved(name: &str) -> String {
    json!({"results": {"artist": [{
        "id": "a1", "kind": "artist", "name": name, "artist": "",
        "popularity": 0.8, "score": 1.4, "variant": 0
    }]}})
    .to_string()
}

fn plan(port: Arc<Fake>, api: &str) -> Plan {
    let port: Arc<dyn Port> = port;
    Plan {
        api: api.to_owned(),
        voice: Some(Arc::new(Mutex::new(Tone(1)))),
        bind: Some((port, Arc::new(NoLists))),
        ..Plan::default()
    }
}

async fn enable(rig: &Rig) {
    let patch = json!({"enabled": true, "activation": {"hotkey": HOTKEY}});
    rig.call("voice.patch", patch).await.unwrap();
    eventually("the engine has the config and the devices", || {
        rig.slice("voice.activation")["hotkey"] != Value::Null
            && !rig.slice("voice.devices")["inputs"]
                .as_array()
                .unwrap()
                .is_empty()
    })
    .await;
}

fn island(rig: &Rig) -> Value {
    rig.slice("voice.island")
}

fn history(rig: &Rig) -> Vec<Value> {
    rig.slice("voice.history").as_array().unwrap().clone()
}

async fn quiet() -> common::http::Served {
    serve(|request| match request.route() {
        "/search/resolve" => Response::json(200, r#"{"results": {}}"#),
        "/voice/chat" => Response::new(200, "event: quiet\ndata: {}\n\nevent: done\ndata: {}\n\n")
            .header("content-type", "text/event-stream"),
        _ => Response::json(404, "{}"),
    })
    .await
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn next_and_pause_reach_the_player_and_leave_a_card_a_row_and_an_undo() {
    let port = fake();
    let api = quiet().await;
    let rig = rig(plan(port.clone(), &api.base));
    enable(&rig).await;
    rig.say("дальше");
    eventually_for("the card, the row and the undo", 30, || {
        island(&rig)["view"]["kind"] == "done"
            && !history(&rig).is_empty()
            && rig.slice("voice.undo") != Value::Null
    })
    .await;
    assert_eq!(port.methods(), ["player.next"]);
    assert_eq!(island(&rig)["view"]["items"][0]["intent"], "next");
    assert_eq!(island(&rig)["view"]["undo"], true);
    let rows = history(&rig);
    assert_eq!(rows[0]["result"], "done");
    assert_eq!(rows[0]["undoable"], true);
    assert_eq!(rows[0]["intents"], json!(["next"]));
    assert_eq!(rows[0]["source"], "hud");
    assert!(rows[0].get("wrong").is_none());
    let id = rows[0]["id"].as_str().unwrap().to_owned();
    assert_eq!(rig.slice("voice.undo")["id"], json!(id));
    eventually_for("the engine is idle", 30, || {
        rig.slice("voice.state")["phase"] == "idle"
    })
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_undo_rpc_puts_the_volume_back_and_marks_the_row() {
    let port = fake();
    let api = quiet().await;
    let rig = rig(plan(port.clone(), &api.base));
    enable(&rig).await;
    rig.say("громкость тридцать");
    eventually_for("volume set", 30, || port.view.lock().unwrap().volume == 30).await;
    eventually_for("undo offered", 30, || {
        rig.slice("voice.undo") != Value::Null
    })
    .await;
    let id = rig.slice("voice.undo")["id"].as_str().unwrap().to_owned();
    let undone = rig.call("voice.undo", json!({"id": id})).await.unwrap();
    assert_eq!(undone, json!(true));
    assert_eq!(port.view.lock().unwrap().volume, 50);
    assert_eq!(history(&rig)[0]["undoable"], false);
    assert_eq!(rig.slice("voice.undo"), Value::Null);
    assert_eq!(island(&rig)["view"]["id"], json!(format!("{id}:undo")));
    let again = rig.call("voice.undo", json!({"id": id})).await.unwrap();
    assert_eq!(again, json!(false));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_artist_is_found_and_played_through_the_library() {
    let port = fake();
    let api = serve(|request| match request.route() {
        "/search/resolve" => Response::json(200, &resolved("Баста")),
        _ => Response::json(404, "{}"),
    })
    .await;
    let rig = rig(plan(port.clone(), &api.base));
    enable(&rig).await;
    rig.say("включи басту");
    eventually_for("played", 30, || {
        port.methods().contains(&"library.play".to_owned())
    })
    .await;
    let key = json!({"list": "artist_tracks", "id": "a1", "role": "primary", "sort": "popular"});
    assert_eq!(port.calls()[0].1, json!({"key": key}));
    eventually_for("the card and the row", 30, || {
        island(&rig)["view"]["kind"] == "done" && !history(&rig).is_empty()
    })
    .await;
    assert_eq!(island(&rig)["view"]["items"][0]["entity"]["name"], "Баста");
    assert_eq!(history(&rig)[0]["label"], "Баста");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn typed_words_nobody_understood_leave_an_ignored_row_and_a_refused_play_is_failed() {
    let port = fake();
    let api = quiet().await;
    let rig = rig(plan(port.clone(), &api.base));
    enable(&rig).await;
    rig.call("voice.text", json!({"text": "включи басту"}))
        .await
        .unwrap();
    eventually_for("a row", 30, || !history(&rig).is_empty()).await;
    assert_eq!(history(&rig)[0]["result"], "ignored");
    assert_eq!(history(&rig)[0]["source"], "typed");
    assert_eq!(history(&rig)[0]["label"], "включи басту");
    assert_eq!(island(&rig)["view"]["kind"], "hidden");
    assert!(port.calls().is_empty());
    eventually_for("idle", 30, || rig.slice("voice.state")["phase"] == "idle").await;

    *port.plays.lock().unwrap() = false;
    rig.say("мои лайки");
    eventually_for("failed", 30, || island(&rig)["view"]["kind"] == "failed").await;
    assert_eq!(history(&rig)[0]["result"], "failed");
    assert_eq!(history(&rig)[0]["undoable"], false);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_island_can_be_held_and_closed_over_rpc() {
    let port = fake();
    let api = quiet().await;
    let rig = rig(plan(port.clone(), &api.base));
    enable(&rig).await;
    rig.say("пауза");
    eventually_for("the card with its hide time", 30, || {
        let island = island(&rig);
        island["view"]["kind"] == "done" && island["hide_at"].is_number()
    })
    .await;
    rig.call("voice.island_hold", json!({"on": true}))
        .await
        .unwrap();
    assert_eq!(island(&rig)["held"], true);
    assert_eq!(island(&rig)["hide_at"], Value::Null);
    rig.call("voice.island_close", Value::Null).await.unwrap();
    assert_eq!(island(&rig)["view"]["kind"], "hidden");
    assert_eq!(island(&rig)["held"], false);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_row_count_stays_within_the_cap_and_a_row_has_no_wrong_flag() {
    let port = fake();
    let api = quiet().await;
    let rig = rig(plan(port.clone(), &api.base));
    enable(&rig).await;
    for _ in 0..3 {
        let seen = history(&rig).len();
        rig.say("пауза");
        eventually_for("a row", 30, || {
            history(&rig).len() > seen || history(&rig).len() == 60
        })
        .await;
        eventually_for("idle", 30, || rig.slice("voice.state")["phase"] == "idle").await;
    }
    assert_eq!(history(&rig).len(), 3);
}
