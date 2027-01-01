use crate::common;

use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use sc_app::WindowState;
use sc_audio::Engine;
use sc_cache::Cache;
use serde_json::{Value, json};
use tokio_tungstenite::tungstenite::Message;

use common::{Fixture, eventually, next, next_slice, slice, subscribe};

const URN: &str = "soundcloud:tracks:1";

fn engine(fixture: &Fixture) -> Engine {
    fixture.host.app().state::<Engine>().clone()
}

fn window(focused: bool) -> WindowState {
    WindowState {
        visible: true,
        focused,
        fullscreen: false,
    }
}

async fn frame(socket: &mut common::Socket) -> Vec<u8> {
    loop {
        let message = tokio::time::timeout(Duration::from_secs(15), socket.next())
            .await
            .expect("no frame in time")
            .unwrap()
            .unwrap();
        if let Message::Binary(bytes) = message {
            return bytes.to_vec();
        }
    }
}

async fn listen(socket: &mut common::Socket, name: &str) -> u8 {
    let message = json!({ "type": "listen", "streams": [name] });
    socket
        .send(Message::text(message.to_string()))
        .await
        .unwrap();
    let answer = next(socket).await;
    answer["ids"][name].as_u64().expect("stream id") as u8
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_spectrum_stream_runs_the_analyser_only_while_listened() {
    let fixture = common::start().await;
    let cookie = fixture.login().await;
    let mut socket = fixture.socket(&cookie).await;
    let engine = engine(&fixture);
    assert!(!engine.spectrum_running());

    let id = listen(&mut socket, sc_player::SPECTRUM_STREAM).await;
    eventually("the analyser starts", async || engine.spectrum_running()).await;
    let track = json!({
        "id": 1,
        "urn": URN,
        "title": "fixture track",
        "duration": 2016,
        "user": { "id": 7, "urn": "soundcloud:users:7", "username": "fixture" },
    });
    fixture
        .rpc(&cookie, "player.play", json!({ "track": track }))
        .await;
    eventually("playback starts", || {
        let engine = engine.clone();
        async move { engine.is_playing() }
    })
    .await;
    let bytes = frame(&mut socket).await;
    assert_eq!(bytes.len(), 257);
    assert_eq!(bytes[0], id);

    let unlisten = json!({ "type": "unlisten", "streams": [sc_player::SPECTRUM_STREAM] });
    socket
        .send(Message::text(unlisten.to_string()))
        .await
        .unwrap();
    eventually("the analyser stops", async || !engine.spectrum_running()).await;

    listen(&mut socket, sc_player::SPECTRUM_STREAM).await;
    eventually("the analyser restarts", async || engine.spectrum_running()).await;
    socket.close(None).await.unwrap();
    eventually("the analyser stops on close", async || {
        !engine.spectrum_running()
    })
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_output_list_refreshes_when_the_window_gains_focus() {
    let fixture = common::start().await;
    let cookie = fixture.login().await;
    let mut socket = fixture.socket(&cookie).await;
    let snapshot = subscribe(&mut socket, &[sc_player::OUTPUT_KEY]).await;
    assert_eq!(
        slice(&snapshot, sc_player::OUTPUT_KEY)["devices"],
        json!([])
    );

    engine(&fixture).simulate_outputs(&["speakers", "headset"]);
    fixture.host.set_window(window(false));
    fixture.host.set_window(window(true));
    loop {
        let value = next_slice(&mut socket, sc_player::OUTPUT_KEY).await;
        if value["devices"]
            .as_array()
            .is_some_and(|list| list.len() == 2)
        {
            break;
        }
    }

    let listed = fixture.rpc(&cookie, "output.list", Value::Null).await;
    assert_eq!(listed["devices"].as_array().unwrap().len(), 2);
    fixture
        .rpc(&cookie, "output.set", json!({ "device": "headset" }))
        .await;
    let output = next_slice(&mut socket, sc_player::OUTPUT_KEY).await;
    assert_eq!(output["selected"], "headset");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_hover_preload_setting_decides_what_a_hover_may_fetch() {
    let fixture = common::start().await;
    let cookie = fixture.login().await;
    let cache = fixture.host.app().state::<Cache>().clone();
    let app = fixture.host.app();
    let hover = json!({ "urn": URN, "kind": "hover" });
    assert!(cache.hover_preload());
    fixture
        .rpc(&cookie, "settings.patch", json!({ "hover_preload": false }))
        .await;
    eventually("the pref follows the setting", async || {
        !cache.hover_preload()
    })
    .await;
    let refused = app
        .dispatch("preview.play", hover.clone())
        .await
        .unwrap_err();
    assert_eq!(refused.code, "preview_uncached");
    fixture
        .rpc(&cookie, "settings.patch", json!({ "hover_preload": true }))
        .await;
    eventually("the pref follows back", async || cache.hover_preload()).await;
    app.dispatch("preview.play", hover).await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_preview_rpc_drives_the_preview_slice() {
    let fixture = common::start().await;
    let cookie = fixture.login().await;
    let mut socket = fixture.socket(&cookie).await;
    subscribe(&mut socket, &[sc_player::PREVIEW_KEY]).await;
    let app = fixture.host.app();

    let started = app
        .dispatch("preview.play", json!({ "urn": URN, "kind": "moment" }))
        .await
        .unwrap();
    assert!(started["start_ms"].is_u64(), "{started}");
    let view = next_slice(&mut socket, sc_player::PREVIEW_KEY).await;
    assert_eq!(view["phase"], "playing");
    assert_eq!(view["urn"], URN);

    app.dispatch("preview.pause", json!({ "paused": true }))
        .await
        .unwrap();
    loop {
        if next_slice(&mut socket, sc_player::PREVIEW_KEY).await["phase"] == "paused" {
            break;
        }
    }
    app.dispatch("preview.set_volume", json!({ "volume": 0.5 }))
        .await
        .unwrap();
    app.dispatch("preview.stop", json!({ "fade_ms": 0 }))
        .await
        .unwrap();
    loop {
        if next_slice(&mut socket, sc_player::PREVIEW_KEY).await["phase"] == "idle" {
            break;
        }
    }
}
