use serde_json::{Map, Value, json};

use crate::body::{
    ArgsSchema, BLOCK_BYTES, CallResult, ChatMessage, ChatRole, HISTORY_MAX, NOTES_MAX,
    RESULTS_MAX, TEXT_MAX, TOOLS_MAX, ToolSpec, build_body, bytes_of,
};
use crate::body_tests::{base_input, map_of};

#[test]
fn history_keeps_the_latest_messages_starting_with_user() {
    let mut input = base_input();
    input.history = (0..31)
        .map(|i| ChatMessage {
            role: if i % 2 == 0 {
                ChatRole::User
            } else {
                ChatRole::Assistant
            },
            text: format!("m{i}"),
        })
        .collect();
    let body = build_body(input);
    assert!(body.history.len() <= HISTORY_MAX);
    assert_eq!(body.history[0].role, ChatRole::User);
    assert_eq!(body.history.last().unwrap().text, "m30");

    let mut long = base_input();
    long.history = vec![ChatMessage {
        role: ChatRole::User,
        text: "я".repeat(900),
    }];
    assert_eq!(build_body(long).history[0].text.chars().count(), TEXT_MAX);
}

#[test]
fn notes_and_tools_are_capped() {
    let mut input = base_input();
    input.notes = (0..40).map(|i| format!("факт {i}")).collect();
    input.tools = (0..80)
        .map(|i| ToolSpec {
            name: format!("t{i}"),
            description: "Tool.".into(),
            args: ArgsSchema::empty(),
            returns: false,
        })
        .collect();
    let body = build_body(input);
    assert_eq!(body.notes.len(), NOTES_MAX);
    assert_eq!(body.notes[NOTES_MAX - 1], "факт 39");
    assert_eq!(body.tools.len(), TOOLS_MAX);
}

#[test]
fn oversized_context_sheds_candidates_queue_screen_then_track() {
    let big = "x".repeat(BLOCK_BYTES);
    let fit = |value: Value| {
        let mut input = base_input();
        input.context = map_of(value);
        Value::Object(build_body(input).context)
    };
    assert_eq!(
        fit(json!({ "playing": true, "queue_next": ["next"], "candidates": [big] })),
        json!({ "playing": true, "queue_next": ["next"] })
    );
    assert_eq!(
        fit(json!({ "playing": true, "queue_next": [big] })),
        json!({ "playing": true })
    );
    assert_eq!(
        fit(json!({ "playing": true, "queue_next": [], "screen": big })),
        json!({ "playing": true })
    );
    assert_eq!(
        fit(json!({ "playing": true, "queue_next": [], "now_playing": { "title": big } })),
        json!({ "playing": true })
    );
    assert_eq!(fit(json!({ "page": big })), json!({}));
}

#[test]
fn results_keep_the_newest_within_the_byte_and_count_caps() {
    let small = |n: usize| CallResult {
        name: "search".into(),
        args: map_of(json!({ "query": format!("q{n}") })),
        result: json!({ "ok": true, "matches": ["x".repeat(3000)] }),
    };
    let mut input = base_input();
    input.results = vec![small(1), small(2), small(3)];
    let kept = build_body(input).results;
    assert!(bytes_of(&kept) <= BLOCK_BYTES);
    let queries: Vec<&str> = kept
        .iter()
        .map(|r| r.args.get("query").and_then(Value::as_str).unwrap())
        .collect();
    assert_eq!(queries, ["q2", "q3"]);

    let mut huge = base_input();
    huge.results = vec![CallResult {
        name: "search".into(),
        args: Map::new(),
        result: json!({ "ok": true, "blob": "x".repeat(9000) }),
    }];
    assert_eq!(
        build_body(huge).results,
        vec![CallResult {
            name: "search".into(),
            args: Map::new(),
            result: json!({ "ok": false, "reason": "too_large" }),
        }]
    );

    let mut many = base_input();
    many.results = (0..RESULTS_MAX + 4)
        .map(|n| CallResult {
            name: "next".into(),
            args: map_of(json!({ "n": n })),
            result: json!({ "ok": true }),
        })
        .collect();
    let kept = build_body(many).results;
    assert_eq!(kept.len(), RESULTS_MAX);
    assert_eq!(kept[0].args, map_of(json!({ "n": 4 })));
}
