mod common;

use common::port::fake;
use common::tools::{FakeNotes, run_one};
use scd_voice_agent::tools::clean_args;
use scd_voice_agent::{ARG_TEXT_MAX, Registry, Stack, TOOL_TARGETS};
use serde_json::json;
use voice_chat::{ArgSpec, ArgType, ArgsSchema, TOOLS_MAX};
#[test]
fn registry_has_stable_unique_4a_tools_with_valid_schemas() {
    let registry = Registry::standard();
    let specs = registry.specs();
    assert_eq!(specs.len(), 20);
    assert!(specs.len() <= TOOLS_MAX);
    assert_eq!(
        registry.names(),
        [
            "pause",
            "resume",
            "next",
            "previous",
            "seek",
            "volume",
            "like",
            "shuffle",
            "repeat",
            "speed",
            "play_likes",
            "play_wave",
            "play_similar",
            "undo",
            "ask_user",
            "talk_mode",
            "remember",
            "forget",
            "open_news",
            "latest_news",
        ]
    );
    for spec in &specs {
        assert!(!spec.description.is_empty() && spec.description.len() <= 480);
        assert_eq!(spec.args.kind, "object");
        for req in &spec.args.required {
            assert!(spec.args.properties.contains_key(req), "{}", spec.name);
        }
    }
    assert!(TOOL_TARGETS.len() >= 14);
}

#[test]
fn args_validate_coerce_cap_and_deny_unknown_fields() {
    let schema = ArgsSchema::object(
        [
            ("mode", ArgSpec::choices(&["set", "up"])),
            ("value", ArgSpec::of(ArgType::Number)),
            ("whole", ArgSpec::of(ArgType::Integer)),
            ("on", ArgSpec::of(ArgType::Boolean)),
            ("note", ArgSpec::of(ArgType::String)),
        ],
        &["mode"],
    );
    let cleaned = clean_args(
        &schema,
        &json!({
            "mode": "SET",
            "value": "40",
            "whole": 2.6,
            "on": "true",
            "note": format!("  {}  ", "а".repeat(ARG_TEXT_MAX + 30))
        }),
    )
    .unwrap();
    assert_eq!(cleaned["mode"], "set");
    assert_eq!(cleaned["value"], 40.0);
    assert_eq!(cleaned["whole"], 3);
    assert_eq!(cleaned["on"], true);
    assert_eq!(
        cleaned["note"].as_str().unwrap().chars().count(),
        ARG_TEXT_MAX
    );

    assert_eq!(
        clean_args(&schema, &json!({ "mode": "sideways" })),
        Err("bad_args:mode".into())
    );
    assert_eq!(clean_args(&schema, &json!({})), Err("bad_args:mode".into()));
    assert_eq!(
        clean_args(&schema, &json!({ "mode": "set", "value": "loud" })),
        Err("bad_args:value".into())
    );
    assert_eq!(
        clean_args(&schema, &json!({ "mode": "set", "on": 1 })),
        Err("bad_args:on".into())
    );

    let registry = Registry::standard();
    let port = fake();
    let notes = FakeNotes::default();
    let mut stack = Stack::default();
    let (extra, ..) = run_one(
        &registry,
        &*port,
        &notes,
        &mut stack,
        "pause",
        json!({ "extra": 1 }),
    );
    assert_eq!(
        extra.result,
        json!({ "ok": false, "reason": "bad_args:extra" })
    );
    assert!(extra.returns);
    let (unknown, ..) = run_one(
        &registry,
        &*port,
        &notes,
        &mut stack,
        "format_disk",
        json!({}),
    );
    assert_eq!(
        unknown.result,
        json!({ "ok": false, "reason": "unknown_tool" })
    );
    assert!(!unknown.returns);
    assert!(port.calls().is_empty());
    let crashed = registry.crashed("pause");
    assert_eq!(crashed.result, json!({ "ok": false, "reason": "failed" }));
    assert!(crashed.returns);
    assert!(!crashed.mark.ok);
}
