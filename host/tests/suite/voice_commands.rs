use crate::common;

use std::time::Duration;

use common::{answer, bases, legacy_files, start_custom};
use sc_api::testing::{Hit, Reply, Server, endpoints};
use scd_voice_agent::VoiceSetup;
use serde_json::{Value, json};

fn track(n: u32, title: &str) -> Value {
    json!({
        "id": n,
        "urn": format!("soundcloud:tracks:{n}"),
        "title": title,
        "duration": 200_000,
        "user": { "id": 7, "urn": "soundcloud:users:7", "username": "fixture" },
    })
}

fn served(hit: &Hit) -> Reply {
    let path = hit.path.split('?').next().unwrap_or_default();
    match path {
        "/me/subscription" => Reply::json(200, r#"{"premium":true}"#),
        "/search/resolve" => Reply::json(
            200,
            &json!({"results": {"artist": [{
                "id": "a1", "kind": "artist", "name": "Баста", "artist": "",
                "popularity": 0.8, "score": 1.4, "variant": 0
            }]}})
            .to_string(),
        ),
        "/artists/a1/tracks" => Reply::json(
            200,
            &json!({"collection": [track(11, "Первый"), track(12, "Второй")], "next_href": null})
                .to_string(),
        ),
        _ => answer(hit),
    }
}

async fn until(what: &str, mut check: impl AsyncFnMut() -> bool) {
    let deadline = std::time::Instant::now() + Duration::from_secs(60);
    while !check().await {
        assert!(
            std::time::Instant::now() < deadline,
            "never happened: {what}"
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

struct Rig {
    _api: Server,
    fixture: common::Fixture,
    cookie: String,
}

async fn boot() -> Rig {
    let api = Server::start(served).await;
    let status = Server::closed().await;
    let base = api.base.clone();
    let fixture = start_custom(legacy_files, |setup| {
        setup.api = endpoints(&base, &base, &status);
        setup.bases = bases(&base);
        setup.voice = VoiceSetup::system();
    })
    .await;
    let cookie = fixture.login().await;
    let patch = json!({"enabled": true, "speak": {"replies": false}});
    fixture.rpc(&cookie, "voice.patch", patch).await;
    Rig {
        _api: api,
        fixture,
        cookie,
    }
}

fn reader(fixture: &common::Fixture) -> impl Fn(&str) -> Value {
    let app = fixture.host.app().clone();
    move |key: &str| {
        let slice = app.snapshot(&[key.to_owned()]);
        (*slice.slices[0].value).clone()
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn typed_commands_drive_the_real_player_and_undo_puts_it_back() {
    let Rig {
        _api,
        fixture,
        cookie,
    } = boot().await;
    let queue = json!([track(1, "Один"), track(2, "Два"), track(3, "Три")]);
    fixture
        .rpc(
            &cookie,
            "player.play",
            json!({"track": track(1, "Один"), "queue": queue}),
        )
        .await;
    let read = reader(&fixture);
    until("playing", async || read("player.now")["playing"] == true).await;

    fixture
        .rpc(&cookie, "voice.text", json!({"text": "дальше"}))
        .await;
    until("next track", async || {
        read("player.now")["track"] == "soundcloud:tracks:2"
    })
    .await;
    until("the card", async || {
        read("voice.island")["view"]["kind"] == "done"
    })
    .await;
    until("the history row", async || {
        read("voice.history")[0]["intents"] == json!(["next"])
    })
    .await;
    until("idle", async || read("voice.state")["phase"] == "idle").await;
    until("undo of next", async || read("voice.undo") != Value::Null).await;
    let id = read("voice.undo")["id"].as_str().unwrap().to_owned();
    let undone = fixture.rpc(&cookie, "voice.undo", json!({"id": id})).await;
    assert_eq!(undone, true);
    until("the first track back", async || {
        read("player.now")["track"] == "soundcloud:tracks:1"
    })
    .await;
    until("the whole queue back", async || {
        read("player.queue")["tracks"].as_array().map(Vec::len) == Some(3)
    })
    .await;

    fixture
        .rpc(&cookie, "voice.text", json!({"text": "пауза"}))
        .await;
    until("paused", async || read("player.now")["playing"] == false).await;
    until("undo offered", async || read("voice.undo") != Value::Null).await;
    let id = read("voice.undo")["id"].as_str().unwrap().to_owned();
    let undone = fixture.rpc(&cookie, "voice.undo", json!({"id": id})).await;
    assert_eq!(undone, true);
    until("playing again", async || {
        read("player.now")["playing"] == true
    })
    .await;
    until("idle", async || read("voice.state")["phase"] == "idle").await;

    fixture
        .rpc(&cookie, "voice.text", json!({"text": "включи басту"}))
        .await;
    until("the artist queue", async || {
        read("player.queue")["tracks"] == json!(["soundcloud:tracks:11", "soundcloud:tracks:12"])
    })
    .await;
    until("the artist card", async || {
        read("voice.island")["view"]["items"][0]["entity"]["name"] == "Баста"
    })
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn every_method_the_commands_call_is_registered() {
    let fixture = start_custom(|_| {}, |setup| setup.voice = VoiceSetup::system()).await;
    let app = fixture.host.app();
    for method in scd_voice_agent::TARGETS {
        assert!(app.has_method(method), "{method} is gone");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn queue_add_puts_the_artist_after_the_current_track_and_undo_removes_it() {
    let Rig {
        _api,
        fixture,
        cookie,
    } = boot().await;
    let queue = json!([track(1, "Один"), track(2, "Два"), track(3, "Три")]);
    let play = json!({"track": track(1, "Один"), "queue": queue});
    fixture.rpc(&cookie, "player.play", play).await;
    let read = reader(&fixture);
    until("playing", async || read("player.now")["playing"] == true).await;

    fixture
        .rpc(
            &cookie,
            "voice.text",
            json!({"text": "добавь басту в очередь"}),
        )
        .await;
    let urns = |ids: &[u32]| {
        json!(
            ids.iter()
                .map(|id| format!("soundcloud:tracks:{id}"))
                .collect::<Vec<_>>()
        )
    };
    until("the artist after the current track", async || {
        read("player.queue")["tracks"] == urns(&[1, 11, 12, 2, 3])
    })
    .await;
    assert_eq!(read("player.now")["track"], "soundcloud:tracks:1");
    assert_eq!(read("player.now")["playing"], true);
    until("the card", async || {
        read("voice.island")["view"]["kind"] == "done"
    })
    .await;
    until("undo offered", async || read("voice.undo") != Value::Null).await;
    let id = read("voice.undo")["id"].as_str().unwrap().to_owned();
    let undone = fixture.rpc(&cookie, "voice.undo", json!({"id": id})).await;
    assert_eq!(undone, true);
    until("the queue as before with track 1 current", async || {
        read("player.queue")["tracks"] == urns(&[1, 2, 3])
            && read("player.now")["track"] == "soundcloud:tracks:1"
    })
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn queue_add_with_nothing_playing_starts_the_first_track() {
    let Rig {
        _api,
        fixture,
        cookie,
    } = boot().await;
    let read = reader(&fixture);
    assert_eq!(read("player.now")["playing"], false);

    fixture
        .rpc(
            &cookie,
            "voice.text",
            json!({"text": "добавь басту в очередь"}),
        )
        .await;
    until("the first track plays", async || {
        read("player.now")["track"] == "soundcloud:tracks:11"
            && read("player.now")["playing"] == true
    })
    .await;
    until("the artist queue", async || {
        read("player.queue")["tracks"] == json!(["soundcloud:tracks:11", "soundcloud:tracks:12"])
    })
    .await;
    until("undo offered", async || read("voice.undo") != Value::Null).await;
    let id = read("voice.undo")["id"].as_str().unwrap().to_owned();
    let undone = fixture.rpc(&cookie, "voice.undo", json!({"id": id})).await;
    assert_eq!(undone, true);
    until("the empty queue and no current track", async || {
        read("player.queue")["tracks"] == json!([]) && read("player.now")["track"] == Value::Null
    })
    .await;
}
