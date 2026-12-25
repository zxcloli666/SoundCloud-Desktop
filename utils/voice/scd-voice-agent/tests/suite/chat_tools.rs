use crate::common;

use std::collections::HashSet;
use std::path::Path;
use std::sync::Arc;

use common::app_rig::AppRig;
use common::tools::voice_tool_label;
use scd_voice_agent::tools::{Args, Attempt, EmptyArgs, Tool, ToolEnv};
use scd_voice_agent::{Registry, all_tool_targets};
use serde_json::{Map, Value};
use voice_chat::{
    ArgsSchema, BLOCK_BYTES, BodyInput, ListenerInput, RelationInput, TOOLS_MAX, build_body,
    bytes_of,
};

const EXPECTED_TOOLS: [&str; 58] = [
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
    "lyrics_align",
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
    "mini_player",
    "mini_player_game_mode",
    "mini_player_click_through",
    "open_discover_charts",
    "open_tag_shop",
    "action_history",
];

const EXPECTED_RETURNS: [&str; 14] = [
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
    "action_history",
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
    assert_eq!(specs.len(), 58);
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
    assert_eq!(all_tool_targets().len(), 61);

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

    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../ui/src/i18n/locales/voice");
    for lang in ["en", "ru", "tr", "ko", "pt", "es", "fr", "uk", "de", "ar"] {
        let raw = std::fs::read_to_string(root.join(format!("{lang}.ts"))).unwrap();
        for tool in EXPECTED_TOOLS {
            let label = voice_tool_label(&raw, tool).unwrap_or_default();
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
