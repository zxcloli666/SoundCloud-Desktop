use crate::common;

use std::sync::{Arc, Mutex};

use common::fakes::Tone;
use common::http::{Response, serve};
use common::rig::{HOTKEY, Plan, eventually, rig};
use scd_voice_agent::VoiceMic;
use serde_json::{Value, json};
use voice_engine::{Command, Outcome};

fn resolved() -> String {
    json!({"results": {"artist": [{
        "id": "a1", "kind": "artist", "name": "Баста", "artist": "",
        "popularity": 0.8, "score": 1.4, "variant": 0
    }]}})
    .to_string()
}

fn speaking(tone: usize) -> Plan {
    Plan {
        voice: Some(Arc::new(Mutex::new(Tone(tone)))),
        commands: Some(Arc::new(|link, command| {
            link.send(Command::Done {
                id: command.id,
                outcome: Outcome {
                    ok: true,
                    speech: "Включаю".into(),
                    ..Outcome::default()
                },
            });
        })),
        ..Plan::default()
    }
}

async fn enable(rig: &common::rig::Rig) {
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

fn phase(rig: &common::rig::Rig) -> String {
    rig.slice("voice.state")["phase"]
        .as_str()
        .unwrap()
        .to_owned()
}

fn error(rig: &common::rig::Rig) -> Value {
    rig.slice("voice.state")["error"]["code"].clone()
}

async fn catalog() -> common::http::Served {
    serve(|request| match request.route() {
        "/search/resolve" => Response::json(200, &resolved()),
        _ => Response::json(404, "{}"),
    })
    .await
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn starting_without_models_says_why_and_access_lists_them() {
    let rig = rig(Plan::default());
    enable(&rig).await;
    eventually("access shows the missing models", || {
        !rig.slice("voice.access")["needed"]
            .as_array()
            .unwrap()
            .is_empty()
    })
    .await;
    assert_eq!(rig.slice("voice.access")["star"], true);
    assert_eq!(rig.slice("voice.access")["models_ready"], false);
    assert_eq!(rig.slice("voice.access")["mic"], "granted");
    assert!(
        !rig.slice("voice.access")["needed"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    rig.call("voice.start", json!({"source": "button"}))
        .await
        .unwrap();
    eventually("the no_models error", || error(&rig) == "no_models").await;
    assert_eq!(phase(&rig), "idle");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_typed_command_is_found_through_the_api_spoken_ducked_and_released() {
    let api = catalog().await;
    let rig = rig(Plan {
        api: api.base.clone(),
        ..speaking(8)
    });
    enable(&rig).await;
    rig.say("включи басту");
    eventually("speaking", || phase(&rig) == "speaking").await;
    assert!(rig.calls.list().contains(&"duck 0.30".to_owned()));
    eventually("idle again", || phase(&rig) == "idle").await;
    eventually("ducking released", || {
        rig.calls
            .list()
            .last()
            .is_some_and(|call| call == "duck 1.00")
    })
    .await;
    assert!(api.count("/search/resolve") >= 1);
    let asked = &api.hits()[0];
    assert_eq!(asked.header("x-session-id"), Some("token"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_duck_level_follows_the_config() {
    let api = catalog().await;
    let rig = rig(Plan {
        api: api.base.clone(),
        ..speaking(3)
    });
    enable(&rig).await;
    rig.call("voice.patch", json!({"duck": 0.55}))
        .await
        .unwrap();
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    rig.say("включи басту");
    eventually("duck at the config value", || {
        rig.calls.list().contains(&"duck 0.55".to_owned())
    })
    .await;
    eventually("released", || {
        rig.calls
            .list()
            .last()
            .is_some_and(|call| call == "duck 1.00")
    })
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn cancel_hushes_the_voice_and_gives_the_music_back() {
    let api = catalog().await;
    let rig = rig(Plan {
        api: api.base.clone(),
        ..speaking(80)
    });
    enable(&rig).await;
    rig.say("включи басту");
    eventually("speaking", || phase(&rig) == "speaking").await;
    rig.call("voice.cancel", json!(null)).await.unwrap();
    eventually("hushed", || rig.calls.list().contains(&"hush".to_owned())).await;
    eventually("idle", || phase(&rig) == "idle").await;
    eventually("released", || {
        rig.calls
            .list()
            .iter()
            .rev()
            .find(|call| call.starts_with("duck"))
            == Some(&"duck 1.00".to_owned())
    })
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn losing_star_stops_the_engine() {
    let api = catalog().await;
    let rig = rig(Plan {
        api: api.base.clone(),
        ..speaking(80)
    });
    enable(&rig).await;
    rig.say("включи басту");
    eventually("speaking", || phase(&rig) == "speaking").await;
    rig.auth.set(common::rig::FakeAuth {
        premium: false,
        logged_in: true,
    });
    eventually("idle without star", || phase(&rig) == "idle").await;
    eventually("access knows", || {
        rig.slice("voice.access")["star"] == false
    })
    .await;
    assert!(rig.calls.list().contains(&"hush".to_owned()));
    assert_eq!(rig.slice("voice.activation")["hotkey"], Value::Null);
    rig.auth.set(common::rig::FakeAuth {
        premium: true,
        logged_in: true,
    });
    eventually("star is back", || rig.slice("voice.access")["star"] == true).await;
    eventually("the key is back", || {
        rig.slice("voice.activation")["hotkey"]["status"] == "ok"
    })
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_hotkey_reaches_the_engine_and_a_taken_chord_is_reported() {
    let rig = rig(Plan::default());
    enable(&rig).await;
    eventually("registered", || {
        rig.slice("voice.activation")["hotkey"]["status"] == "ok"
    })
    .await;
    rig.press_key(scd_hotkeys::KeyState::Pressed);
    eventually("press reached the engine", || error(&rig) == "no_models").await;
    rig.press_key(scd_hotkeys::KeyState::Released);
    rig.call("voice.patch", json!({"enabled": false}))
        .await
        .unwrap();
    eventually("key released with the voice", || {
        rig.slice("voice.activation")["hotkey"] == Value::Null
    })
    .await;

    let taken = common::rig::rig(Plan {
        taken: Some(HOTKEY),
        ..Plan::default()
    });
    enable(&taken).await;
    eventually("taken", || {
        taken.slice("voice.activation")["hotkey"]["status"] == "taken"
    })
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_mic_is_asked_once_and_a_denied_one_opens_the_settings() {
    let asking = rig(Plan {
        mic: VoiceMic::Undetermined,
        ..Plan::default()
    });
    enable(&asking).await;
    asking.call("voice.mic_access", json!(null)).await.unwrap();
    eventually("granted", || {
        asking.slice("voice.access")["mic"] == "granted"
    })
    .await;
    assert_eq!(*asking.permission.asked.lock().unwrap(), 1);
    assert!(asking.opens.lock().unwrap().is_empty());

    let denied = rig(Plan {
        mic: VoiceMic::Denied,
        ..Plan::default()
    });
    enable(&denied).await;
    denied.call("voice.mic_access", json!(null)).await.unwrap();
    let settings_pages = if cfg!(target_os = "linux") { 0 } else { 1 };
    assert_eq!(denied.opens.lock().unwrap().len(), settings_pages);
    assert_eq!(*denied.permission.asked.lock().unwrap(), 0);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_preview_shows_while_it_plays_and_clears_on_the_real_end() {
    let rig = rig(Plan::default());
    enable(&rig).await;
    let unknown = rig.call("voice.preview", json!({"voice": "nobody"})).await;
    assert!(unknown.is_err());
    rig.call("voice.preview", json!({"voice": "loli"}))
        .await
        .unwrap();
    eventually("playing", || {
        rig.slice("voice.preview")["playing"] == "loli"
    })
    .await;
    let before = rig.version("voice.preview");
    eventually("ended", || {
        rig.slice("voice.preview")["playing"] == Value::Null
    })
    .await;
    assert!(rig.version("voice.preview") > before);
    assert!(
        rig.calls
            .list()
            .iter()
            .any(|call| call.starts_with("speak "))
    );

    rig.call("voice.preview", json!({"voice": "moriarty"}))
        .await
        .unwrap();
    eventually("playing again", || {
        rig.slice("voice.preview")["playing"] == "moriarty"
    })
    .await;
    rig.call("voice.preview_stop", json!(null)).await.unwrap();
    eventually("stopped", || {
        rig.slice("voice.preview")["playing"] == Value::Null
    })
    .await;
}
