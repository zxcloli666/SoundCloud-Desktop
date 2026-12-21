use crate::common;

use common::{Fixture, wait_slice};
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
    assert_eq!(eq["sound_section"], "eq");
    fixture
        .rpc(&cookie, "ui.set_sound_open", json!({ "open": false }))
        .await;
    let reopened = fixture.rpc(&cookie, "ui.toggle_sound", json!(null)).await;
    assert_eq!(reopened["sound_open"], true);
    assert_eq!(reopened["sound_section"], "main");

    let effects = fixture
        .rpc(
            &cookie,
            "ui.toggle_sound_section",
            json!({ "section": "effects" }),
        )
        .await;
    assert_eq!(effects["sound_section"], "effects");
    let back = fixture
        .rpc(
            &cookie,
            "ui.toggle_sound_section",
            json!({ "section": "effects" }),
        )
        .await;
    assert_eq!(back["sound_section"], "main");
    assert_eq!(read(&fixture, UI_SHELL_KEY)["sound_open"], true);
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

    let panel = wait_slice(
        &fixture,
        "the panel follows the eq and the pitch",
        UI_SOUND_KEY,
        |v| v["pitch"]["text"] == "-1.5",
    )
    .await;
    assert_eq!(
        panel["gains"],
        json!(["+6", "+5", "+4", "+2", "0", "0", "0", "0", "0", "0"])
    );
    assert_eq!(panel["gain_top"], "+12");
    assert_eq!(panel["gain_bottom"], "-12");
    assert!(
        panel["preamp"].as_str().unwrap().starts_with('-'),
        "{panel}"
    );
    assert_eq!(panel["pitch_auto"], false);
    assert_eq!(panel["pitch"]["changed"], true);
    assert_eq!(panel["pitch"]["min"], -12.0);
    assert_eq!(panel["pitch"]["step"], 0.5);
    assert_eq!(panel["rate"]["text"], "1x");
    assert_eq!(panel["rate"]["changed"], false);
    assert_eq!(panel["rate"]["min"], 0.5);
    assert_eq!(panel["rate"]["max"], 2.0);
    assert_eq!(panel["rate"]["step"], 0.01);
    assert_eq!(
        panel["speed_presets"],
        json!([
            { "rate": 0.75, "text": "0.75x" },
            { "rate": 0.9, "text": "0.9x" },
            { "rate": 1.0, "text": "1x" },
            { "rate": 1.1, "text": "1.1x" },
            { "rate": 1.25, "text": "1.25x" },
            { "rate": 1.5, "text": "1.5x" },
        ])
    );
    assert_eq!(panel["sleep_minutes"], json!([15, 30, 45, 60]));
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
    wait_slice(&fixture, "the track plays", "player.clock", |v| {
        v["playing"] == true
    })
    .await;

    fixture
        .rpc(&cookie, "ui.sound_mark_loop", json!({ "bound": "b" }))
        .await;
    assert_eq!(read(&fixture, "player.now")["ab_loop"], Value::Null);

    fixture
        .rpc(&cookie, "ui.sound_mark_loop", json!({ "bound": "a" }))
        .await;
    let a = read(&fixture, "player.now")["ab_loop"]["a"]
        .as_f64()
        .unwrap();
    wait_slice(
        &fixture,
        "the clock moves past A",
        "player.clock",
        |clock| clock["pos"].as_f64().unwrap_or(0.0) > a + 0.4,
    )
    .await;
    fixture
        .rpc(&cookie, "ui.sound_mark_loop", json!({ "bound": "b" }))
        .await;
    let ab = read(&fixture, "player.now")["ab_loop"].clone();
    assert_eq!(ab["a"].as_f64(), Some(a));
    assert!(ab["b"].as_f64().unwrap() > a, "{ab}");
}
