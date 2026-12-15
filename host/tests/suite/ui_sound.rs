use crate::common;

use common::{Fixture, eventually};
use scd_host::{UI_SHELL_KEY, UI_SOUND_KEY};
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

fn read(fixture: &Fixture, key: &str) -> Value {
    (*fixture.host.app().store().get(key).unwrap().value).clone()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_sound_button_opens_the_main_view_after_a_section_was_shown() {
    let fixture = common::start().await;
    let cookie = fixture.login().await;

    let eq = fixture
        .rpc(&cookie, "ui.open_sound_section", json!({ "section": "eq" }))
        .await;
    assert_eq!(eq["soundSection"], "eq");
    fixture
        .rpc(&cookie, "ui.set_sound_open", json!({ "open": false }))
        .await;
    let reopened = fixture.rpc(&cookie, "ui.toggle_sound", json!(null)).await;
    assert_eq!(reopened["soundOpen"], true);
    assert_eq!(reopened["soundSection"], "main");

    let effects = fixture
        .rpc(
            &cookie,
            "ui.toggle_sound_section",
            json!({ "section": "effects" }),
        )
        .await;
    assert_eq!(effects["soundSection"], "effects");
    let back = fixture
        .rpc(
            &cookie,
            "ui.toggle_sound_section",
            json!({ "section": "effects" }),
        )
        .await;
    assert_eq!(back["soundSection"], "main");
    assert_eq!(read(&fixture, UI_SHELL_KEY)["soundOpen"], true);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_sound_panel_shows_readouts_ranges_and_sleep_choices() {
    let fixture = common::start().await;
    let cookie = fixture.login().await;
    fixture.rpc(&cookie, "ui.toggle_sound", json!(null)).await;
    fixture
        .rpc(
            &cookie,
            "sound.apply_eq_preset",
            json!({ "id": "bassBoost" }),
        )
        .await;
    fixture
        .rpc(&cookie, "player.set_pitch", json!({ "semitones": -1.5 }))
        .await;

    eventually("the panel follows the eq and the pitch", async || {
        read(&fixture, UI_SOUND_KEY)["pitch"]["text"] == "-1.5"
    })
    .await;
    let panel = read(&fixture, UI_SOUND_KEY);
    assert_eq!(
        panel["gains"],
        json!(["+6", "+5", "+4", "+2", "0", "0", "0", "0", "0", "0"])
    );
    assert_eq!(panel["gainTop"], "+12");
    assert_eq!(panel["gainBottom"], "-12");
    assert!(
        panel["preamp"].as_str().unwrap().starts_with('-'),
        "{panel}"
    );
    assert_eq!(panel["pitchAuto"], false);
    assert_eq!(panel["pitch"]["changed"], true);
    assert_eq!(panel["pitch"]["min"], -12.0);
    assert_eq!(panel["pitch"]["step"], 0.5);
    assert_eq!(panel["rate"]["text"], "1x");
    assert_eq!(panel["rate"]["changed"], false);
    assert_eq!(panel["rate"]["min"], 0.5);
    assert_eq!(panel["rate"]["max"], 2.0);
    assert_eq!(panel["rate"]["step"], 0.01);
    assert_eq!(
        panel["speedPresets"],
        json!([
            { "rate": 0.75, "text": "0.75x" },
            { "rate": 0.9, "text": "0.9x" },
            { "rate": 1.0, "text": "1x" },
            { "rate": 1.1, "text": "1.1x" },
            { "rate": 1.25, "text": "1.25x" },
            { "rate": 1.5, "text": "1.5x" },
        ])
    );
    assert_eq!(panel["sleepMinutes"], json!([15, 30, 45, 60]));
    assert_eq!(panel["fx"]["room"], "50%");
    assert_eq!(panel["fx"]["warmth"], "55%");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_loop_buttons_set_a_then_b_at_the_playing_position() {
    let fixture = common::start().await;
    let cookie = fixture.login().await;
    fixture
        .rpc(&cookie, "player.play", json!({ "track": track() }))
        .await;
    eventually("the track plays", async || {
        read(&fixture, "player.clock")["playing"] == true
    })
    .await;

    fixture
        .rpc(&cookie, "ui.sound_mark_loop", json!({ "bound": "b" }))
        .await;
    assert_eq!(read(&fixture, "player.now")["abLoop"], Value::Null);

    fixture
        .rpc(&cookie, "ui.sound_mark_loop", json!({ "bound": "a" }))
        .await;
    let a = read(&fixture, "player.now")["abLoop"]["a"]
        .as_f64()
        .unwrap();
    eventually("the clock moves past A", async || {
        let clock = read(&fixture, "player.clock");
        clock["pos"].as_f64().unwrap_or(0.0) > a + 0.4
    })
    .await;
    fixture
        .rpc(&cookie, "ui.sound_mark_loop", json!({ "bound": "b" }))
        .await;
    let ab = read(&fixture, "player.now")["abLoop"].clone();
    assert_eq!(ab["a"].as_f64(), Some(a));
    assert!(ab["b"].as_f64().unwrap() > a, "{ab}");
}
