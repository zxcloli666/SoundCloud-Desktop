mod common;

use std::collections::HashSet;
use std::path::Path;
use std::sync::Arc;

use common::app_rig::AppRig;
use common::port::fake;
use common::tools::{FakeNotes, run_one};
use scd_voice_agent::tools::{Args, Attempt, EmptyArgs, Tool, ToolEnv, clean_args};
use scd_voice_agent::{ARG_TEXT_MAX, Registry, Stack, all_tool_targets};
use serde_json::{Map, Value, json};
use voice_chat::{
    ArgSpec, ArgType, ArgsSchema, BLOCK_BYTES, BodyInput, ListenerInput, RelationInput, TOOLS_MAX,
    build_body, bytes_of,
};

const EXPECTED_TOOLS: [&str; 51] = [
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
    "play",
    "queue_add",
    "search",
    "play_found",
    "list_tracks",
    "play_list",
    "open_page",
    "get_settings",
    "set_setting",
    "app_icon",
    "lyrics",
    "queue_list",
    "queue_clear",
    "add_to_playlist",
    "screen",
    "press",
    "type_text",
    "scroll",
    "play_screen",
    "open_item",
    "sleep_timer",
    "effect",
    "sound_window",
    "player_buttons",
    "player_button",
    "play_station",
    "dislike",
    "superlike",
    "together",
    "open_rooms",
    "go_plus_quality",
    "ask_user",
    "talk_mode",
    "remember",
    "forget",
    "open_news",
    "latest_news",
];

const EXPECTED_RETURNS: [&str; 13] = [
    "play",
    "queue_add",
    "search",
    "list_tracks",
    "get_settings",
    "queue_list",
    "screen",
    "scroll",
    "player_buttons",
    "together",
    "open_rooms",
    "go_plus_quality",
    "latest_news",
];

struct DummyTool(&'static str);

impl Tool for DummyTool {
    fn name(&self) -> &'static str {
        self.0
    }

    fn description(&self) -> &'static str {
        "Synthetic tool for testing registry cap."
    }

    fn args(&self) -> ArgsSchema {
        EmptyArgs::schema()
    }

    fn run(&self, _: &Value, _: &mut ToolEnv<'_>) -> Attempt {
        Ok(None)
    }
}

#[test]
fn registry_has_stable_unique_4b_tools_with_valid_schemas_and_64_cap() {
    let registry = Registry::standard();
    let specs = registry.specs();
    assert_eq!(registry.names(), EXPECTED_TOOLS);
    assert_eq!(specs.len(), 51);
    assert!(specs.len() <= TOOLS_MAX);
    let unique: HashSet<&str> = registry.names().into_iter().collect();
    assert_eq!(unique.len(), specs.len());
    let returning: Vec<&str> = specs
        .iter()
        .filter(|spec| spec.returns)
        .map(|spec| spec.name.as_str())
        .collect();
    assert_eq!(returning, EXPECTED_RETURNS);
    for spec in &specs {
        assert!(spec.name.len() <= 32, "{}", spec.name);
        assert!(
            spec.name
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'),
            "{}",
            spec.name
        );
        assert!(
            spec.description.len() > 10 && spec.description.len() <= 480,
            "{}: {}",
            spec.name,
            spec.description.len()
        );
        assert_eq!(spec.args.kind, "object");
        for req in &spec.args.required {
            assert!(spec.args.properties.contains_key(req), "{}", spec.name);
        }
    }
    assert_eq!(all_tool_targets().len(), 50);

    let names: Vec<&'static str> = (0..70)
        .map(|n| -> &'static str { Box::leak(format!("t_{n}").into_boxed_str()) })
        .collect();
    let mut extras: Vec<Arc<dyn Tool>> =
        names.iter().map(|n| Arc::new(DummyTool(n)) as _).collect();
    extras.push(Arc::new(DummyTool("t_0")));
    let capped = Registry::new(extras);
    assert_eq!(capped.names().len(), TOOLS_MAX);
    assert_eq!(capped.names()[0], "t_0");
    assert_eq!(capped.names()[TOOLS_MAX - 1], "t_63");
}

#[test]
fn body_caps_hold_with_full_tool_list_and_locales_cover_all_tools() {
    let specs = Registry::standard().specs();
    let body = build_body(BodyInput {
        text: "привет".into(),
        persona: "loli".into(),
        language: "ru".into(),
        context: Map::new(),
        history: Vec::new(),
        notes: Vec::new(),
        tools: specs.clone(),
        results: Vec::new(),
        quiet: false,
        listener: ListenerInput::default(),
        relation: RelationInput::default(),
    });
    assert_eq!(body.tools.len(), EXPECTED_TOOLS.len());
    assert!(bytes_of(&body.context) <= BLOCK_BYTES);
    assert!(bytes_of(&body.results) <= BLOCK_BYTES);

    let doubled: Vec<_> = specs.iter().chain(specs.iter()).cloned().collect();
    let capped_body = build_body(BodyInput {
        text: "привет".into(),
        persona: "loli".into(),
        language: "ru".into(),
        context: Map::new(),
        history: Vec::new(),
        notes: Vec::new(),
        tools: doubled,
        results: Vec::new(),
        quiet: false,
        listener: ListenerInput::default(),
        relation: RelationInput::default(),
    });
    assert_eq!(capped_body.tools.len(), TOOLS_MAX);

    let root =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../desktop/src/i18n/locales/voice");
    for lang in ["en", "ru", "tr", "ko", "pt", "es", "fr"] {
        let raw = std::fs::read_to_string(root.join(format!("{lang}.json"))).unwrap();
        let json: Value = serde_json::from_str(&raw).unwrap();
        let labels = json["voice"]["chat"]["tools"].as_object().unwrap();
        for tool in EXPECTED_TOOLS {
            let label = labels.get(tool).and_then(Value::as_str).unwrap_or_default();
            assert!(!label.trim().is_empty(), "{lang}: missing {tool}");
        }
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn registry_for_port_hides_tools_whose_target_rpc_is_missing() {
    let full = AppRig::start(None);
    assert_eq!(full.registry().names(), EXPECTED_TOOLS);

    let no_sleep = AppRig::start_without(None, &["sleep.start"]);
    assert!(!no_sleep.registry().names().contains(&"sleep_timer"));
    assert!(no_sleep.registry().names().contains(&"effect"));

    let no_rooms = AppRig::start_without(None, &["rooms.open_list"]);
    assert!(!no_rooms.registry().names().contains(&"together"));
    assert!(!no_rooms.registry().names().contains(&"open_rooms"));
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
