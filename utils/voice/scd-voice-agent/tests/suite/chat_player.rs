use crate::common;

use common::port::fake;
use common::tools::{FakeNotes, run_one};
use scd_voice_agent::{Port, Registry, Stack, VoiceIntent};
use serde_json::{Value, json};
#[test]
fn every_player_tool_dispatches_exact_rpc_and_args_and_pushes_undo() {
    let registry = Registry::standard();
    let port = fake();
    let notes = FakeNotes::default();
    let mut stack = Stack::default();

    let calls = [
        ("pause", json!({}), "player.pause", Value::Null),
        ("resume", json!({}), "player.resume", Value::Null),
        ("next", json!({}), "player.next", Value::Null),
        ("previous", json!({}), "player.prev", Value::Null),
        (
            "seek",
            json!({ "mode": "forward", "seconds": 15 }),
            "player.seek",
            json!({ "pos": 45.0 }),
        ),
        (
            "seek",
            json!({ "mode": "to", "seconds": 90 }),
            "player.seek",
            json!({ "pos": 90.0 }),
        ),
        (
            "volume",
            json!({ "mode": "set", "value": 250 }),
            "player.set_volume",
            json!({ "volume": 200.0 }),
        ),
        (
            "volume",
            json!({ "mode": "down", "value": 20 }),
            "player.set_volume",
            json!({ "volume": 180.0 }),
        ),
        (
            "volume",
            json!({ "mode": "mute" }),
            "player.set_volume",
            json!({ "volume": 0.0 }),
        ),
        (
            "volume",
            json!({ "mode": "unmute" }),
            "player.set_volume",
            json!({ "volume": 60.0 }),
        ),
        (
            "like",
            json!({ "on": true }),
            "library.like",
            json!({ "urn": "soundcloud:tracks:2", "on": true }),
        ),
        (
            "shuffle",
            json!({ "on": true }),
            "player.set_shuffle",
            json!({ "on": true }),
        ),
        (
            "repeat",
            json!({ "mode": "all" }),
            "player.set_repeat",
            json!({ "mode": "all" }),
        ),
        (
            "speed",
            json!({ "rate": 3.0 }),
            "player.set_rate",
            json!({ "rate": 2.0 }),
        ),
        (
            "speed",
            json!({ "rate": 1.0 }),
            "player.reset_rate",
            Value::Null,
        ),
        (
            "play_likes",
            json!({}),
            "library.play",
            json!({ "key": { "list": "likes" } }),
        ),
        (
            "play_wave",
            json!({}),
            "library.play",
            json!({ "key": { "list": "home_wave" } }),
        ),
        (
            "play_similar",
            json!({}),
            "library.play",
            json!({ "key": { "list": "similar_wave", "urn": "soundcloud:tracks:9" } }),
        ),
    ];

    for (name, args, expected_method, expected_args) in calls {
        let before = port.calls().len();
        let (ran, ..) = run_one(&registry, &*port, &notes, &mut stack, name, args);
        assert_eq!(ran.result["ok"], true, "{name}");
        let recorded = port.calls();
        assert_eq!(recorded.len(), before + 1, "{name}");
        assert_eq!(recorded[before].0, expected_method, "{name}");
        assert_eq!(recorded[before].1, expected_args, "{name}");
    }

    let (no_val, ..) = run_one(
        &registry,
        &*port,
        &notes,
        &mut stack,
        "volume",
        json!({ "mode": "set" }),
    );
    assert_eq!(
        no_val.result,
        json!({ "ok": false, "reason": "bad_args:value" })
    );
    assert!(no_val.returns);

    let mut fresh_stack = Stack::default();
    let fresh_port = fake();
    let (_, undo, ..) = run_one(
        &registry,
        &*fresh_port,
        &notes,
        &mut fresh_stack,
        "volume",
        json!({ "mode": "set", "value": 80 }),
    );
    assert!(undo);
    assert_eq!(fresh_port.view().volume, 80);
    let (undone, ..) = run_one(
        &registry,
        &*fresh_port,
        &notes,
        &mut fresh_stack,
        "undo",
        json!({}),
    );
    assert_eq!(undone.result, json!({ "ok": true }));
    assert_eq!(undone.mark.intent, Some(VoiceIntent::Undo));
    assert_eq!(fresh_port.view().volume, 50);
    let (empty_undo, ..) = run_one(
        &registry,
        &*fresh_port,
        &notes,
        &mut fresh_stack,
        "undo",
        json!({}),
    );
    assert_eq!(
        empty_undo.result,
        json!({ "ok": false, "reason": "nothing_to_undo" })
    );
}
