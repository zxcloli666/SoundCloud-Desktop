use serde_json::{Map, Value, json};

use crate::body::{
    ArgsSchema, BodyInput, ListenerBody, ListenerInput, NAME_MAX, OWN_MAX, RelationBody,
    RelationInput, TEXT_MAX, ToolSpec, build_body, bytes_of,
};

pub(crate) fn base_input() -> BodyInput {
    let mut context = Map::new();
    context.insert("playing".into(), json!(true));
    BodyInput {
        text: "как дела".into(),
        persona: "loli".into(),
        language: "ru".into(),
        context,
        history: Vec::new(),
        notes: Vec::new(),
        tools: vec![ToolSpec {
            name: "pause".into(),
            description: "Pause playback.".into(),
            args: ArgsSchema::empty(),
            returns: false,
        }],
        results: Vec::new(),
        quiet: false,
        listener: ListenerInput::default(),
        relation: RelationInput::default(),
    }
}

pub(crate) fn map_of(value: Value) -> Map<String, Value> {
    value.as_object().cloned().unwrap_or_default()
}

#[test]
fn the_body_carries_the_agreed_fields_and_drops_empty_listener_and_relation() {
    let mut input = base_input();
    input.notes = vec!["Любит джаз".into()];
    let body = build_body(input);
    let raw = serde_json::to_value(&body).unwrap();
    let mut keys: Vec<&str> = raw
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        [
            "context", "history", "language", "notes", "persona", "quiet", "results", "text",
            "tools"
        ]
    );
    assert_eq!(body.persona, "loli");
    assert_eq!(body.language, "ru");
    assert!(!body.quiet);
    assert!(bytes_of(&body) < 256 * 1024);

    let mut quiet = base_input();
    quiet.quiet = true;
    assert!(build_body(quiet).quiet);
}

#[test]
fn text_is_cut_by_characters_not_bytes() {
    let mut input = base_input();
    input.text = format!("  {}  ", "🎧".repeat(TEXT_MAX + 20));
    let body = build_body(input);
    assert_eq!(body.text.chars().count(), TEXT_MAX);
}

#[test]
fn listener_and_relation_follow_the_wire_shape_and_caps() {
    for (listener, relation) in [
        (
            ListenerInput {
                gender: None,
                name: "   ".into(),
                address: None,
            },
            RelationInput::default(),
        ),
        (
            ListenerInput {
                gender: None,
                name: "\n\t \u{2028}".into(),
                address: None,
            },
            RelationInput {
                role: Some("own".into()),
                own: String::new(),
            },
        ),
        (
            ListenerInput::default(),
            RelationInput {
                role: Some("own".into()),
                own: " \r\n ".into(),
            },
        ),
        (
            ListenerInput::default(),
            RelationInput {
                role: None,
                own: "ignored".into(),
            },
        ),
    ] {
        let mut input = base_input();
        input.listener = listener;
        input.relation = relation;
        let body = build_body(input);
        assert!(body.listener.is_none());
        assert!(body.relation.is_none());
    }

    let mut input = base_input();
    input.listener = ListenerInput {
        gender: Some("female".into()),
        name: "  Аня ".into(),
        address: Some("informal".into()),
    };
    input.relation = RelationInput {
        role: Some("butler".into()),
        own: "старый свой текст".into(),
    };
    let body = build_body(input);
    assert_eq!(
        body.listener,
        Some(ListenerBody {
            gender: Some("female".into()),
            name: Some("Аня".into()),
            address: Some("informal".into()),
        })
    );
    assert_eq!(
        body.relation,
        Some(RelationBody::Preset {
            preset: "butler".into()
        })
    );
    let wire = json!({ "listener": body.listener, "relation": body.relation });
    assert_eq!(
        wire,
        json!({
            "listener": { "gender": "female", "name": "Аня", "address": "informal" },
            "relation": { "preset": "butler" }
        })
    );

    let mut capped = base_input();
    capped.listener.name = "🎧".repeat(NAME_MAX + 5);
    capped.relation = RelationInput {
        role: Some("own".into()),
        own: "я".repeat(OWN_MAX + 50),
    };
    let body = build_body(capped);
    assert_eq!(
        body.listener.unwrap().name.unwrap().chars().count(),
        NAME_MAX
    );
    assert_eq!(
        body.relation,
        Some(RelationBody::Own {
            own: "я".repeat(OWN_MAX)
        })
    );

    let mut controls = base_input();
    controls.listener.name = "\u{1F469}\u{200D}\u{1F4BB} Аня".into();
    controls.relation = RelationInput {
        role: Some("own".into()),
        own: "а\u{0000}б\u{0007}в\u{007f}г\u{0085}д\u{2028}е\u{2029}ж\r\nз".into(),
    };
    let body = build_body(controls);
    assert_eq!(
        body.listener.unwrap().name.as_deref(),
        Some("\u{1F469}\u{200D}\u{1F4BB} Аня")
    );
    assert_eq!(
        body.relation,
        Some(RelationBody::Own {
            own: "а б в г д е ж  з".into()
        })
    );
}
