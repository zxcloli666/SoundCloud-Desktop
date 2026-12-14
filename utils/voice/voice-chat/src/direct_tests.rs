use serde_json::{Map, json};

use crate::anthropic::{AnthropicStreamParser, build_request as build_anthropic};
use crate::body::{
    ArgSpec, ArgType, ArgsSchema, BodyInput, CallResult, ChatBody, ChatMessage, ChatRole,
    ListenerInput, RelationInput, ToolSpec, build_body,
};
use crate::event::ChatEvent;
use crate::openai::{OpenAiStreamParser, build_request as build_openai};
use crate::prompt::{PronunciationStream, build_prompt, split_pronunciation};

fn sample_body() -> ChatBody {
    let mut context = Map::new();
    context.insert("now_playing".into(), json!({"title": "Группа крови"}));
    build_body(BodyInput {
        text: "включи Queen".into(),
        persona: "loli".into(),
        language: "ru".into(),
        context,
        history: vec![
            ChatMessage {
                role: ChatRole::User,
                text: "привет".into(),
            },
            ChatMessage {
                role: ChatRole::Assistant,
                text: "Привет!".into(),
            },
        ],
        notes: vec!["любит рок".into()],
        tools: vec![ToolSpec {
            name: "play".into(),
            description: "Play music".into(),
            args: ArgsSchema::object([("query", ArgSpec::of(ArgType::String))], &["query"]),
            returns: false,
        }],
        results: Vec::new(),
        quiet: true,
        listener: ListenerInput {
            gender: Some("male".into()),
            name: "Саша".into(),
            address: Some("informal".into()),
        },
        relation: RelationInput {
            role: Some("friend".into()),
            own: String::new(),
        },
    })
}

#[test]
fn prompt_includes_persona_language_listener_notes_context_tools_and_quiet() {
    let body = sample_body();
    let (system, messages) = build_prompt(&body);

    assert!(system.contains("Лоля"));
    assert!(system.contains("Loli"));
    assert!(system.contains("Language: Reply in the language with the code \"ru\""));
    assert!(system.contains("The user is a man"));
    assert!(system.contains("<listener_name>"));
    assert!(system.contains("Саша"));
    assert!(system.contains("informally"));
    assert!(system.contains("close friend"));
    assert!(system.contains("<notes>"));
    assert!(system.contains("любит рок"));
    assert!(system.contains("<app_state>"));
    assert!(system.contains("Группа крови"));
    assert!(system.contains("[[name|reading]]"));
    assert!(system.contains("Staying silent"));
    assert!(system.contains("Use only the provided tools"));

    assert_eq!(messages.len(), 3);
    assert_eq!(messages[0].role, ChatRole::User);
    assert_eq!(messages[1].role, ChatRole::Assistant);
    assert_eq!(messages[2].role, ChatRole::User);
    assert_eq!(messages[2].content, "включи Queen");

    for (persona, marker) in [
        ("moriarty", "Мориарти"),
        ("af_heart", "Heart"),
        ("am_michael", "Michael"),
        ("default", "дружелюбный голосовой помощник"),
    ] {
        let mut b = sample_body();
        b.persona = persona.into();
        let (sys, _) = build_prompt(&b);
        assert!(sys.contains(marker), "{persona}");
    }
}

#[test]
fn pronunciation_splitter_handles_inline_and_chunked_marks() {
    let (display, spoken) = split_pronunciation("Включаю [[Queen|Куин]] и [[Muse|Мьюз]]!");
    assert_eq!(display, "Включаю Queen и Muse!");
    assert_eq!(spoken, "Включаю Куин и Мьюз!");

    let mut stream = PronunciationStream::default();
    let mut pieces = Vec::new();
    for chunk in ["Слушаем [[$uicide", "boy$|Суисайд", "бойз]] сейчас"] {
        pieces.extend(stream.push(chunk));
    }
    pieces.extend(stream.finish());
    assert_eq!(
        pieces,
        vec![
            ("Слушаем ".into(), None),
            ("$uicideboy$".into(), Some("Суисайдбойз".into())),
            (" сейчас".into(), None),
        ]
    );
}

#[test]
fn openai_request_and_stream_with_think_and_tool_calls() {
    let body = sample_body();
    let extra = vec![CallResult {
        name: "search".into(),
        args: Map::new(),
        result: json!({"ok": true}),
    }];
    let req = build_openai(&body, "qwen3.5-4b", &extra);
    assert_eq!(req["model"], "qwen3.5-4b");
    assert_eq!(req["stream"], true);
    assert_eq!(req["tools"][0]["type"], "function");
    assert_eq!(req["tools"][0]["function"]["name"], "play");
    let last_msg = req["messages"].as_array().unwrap().last().unwrap();
    assert!(
        last_msg["content"]
            .as_str()
            .unwrap()
            .contains("<tool_results>")
    );

    let mut parser = OpenAiStreamParser::new(false);
    let stream = concat!(
        "data: {\"choices\":[{\"delta\":{\"content\":\"<thi\"}}]}\n\n",
        "data: {\"choices\":[{\"delta\":{\"content\":\"nk>secret reasoning</thi\"}}]}\n\n",
        "data: {\"choices\":[{\"delta\":{\"content\":\"nk>Включаю [[Queen|Куин]].\"}}]}\n\n",
        "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"function\":{\"name\":\"pl\",\"arguments\":\"{\\\"qu\"}}]}}]}\n\n",
        "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"function\":{\"name\":\"ay\",\"arguments\":\"ery\\\":\\\"Queen\\\"}\"}}]},\"finish_reason\":\"tool_calls\"}]}\n\n",
        "data: [DONE]\n\n"
    );

    let mut events = Vec::new();
    for chunk in stream.as_bytes().chunks(13) {
        events.extend(parser.push(chunk));
    }

    assert_eq!(
        events,
        vec![
            ChatEvent::Say {
                text: "Включаю ".into(),
                spoken: None,
            },
            ChatEvent::Say {
                text: "Queen".into(),
                spoken: Some("Куин".into()),
            },
            ChatEvent::Say {
                text: ".".into(),
                spoken: None,
            },
            ChatEvent::Action {
                name: "play".into(),
                args: json!({"query": "Queen"}),
            },
            ChatEvent::Done,
        ]
    );
}

#[test]
fn openai_quiet_when_no_speech_or_actions() {
    let mut parser = OpenAiStreamParser::new(true);
    let stream = "data: {\"choices\":[{\"delta\":{\"content\":\"<think>nothing</think>   \"},\"finish_reason\":\"stop\"}]}\n\ndata: [DONE]\n\n";
    let events = parser.push(stream.as_bytes());
    assert_eq!(events, vec![ChatEvent::Quiet, ChatEvent::Done]);
}

#[test]
fn anthropic_request_and_stream_text_tool_and_error() {
    let body = sample_body();
    let req = build_anthropic(&body, "claude-sonnet-4-5");
    assert_eq!(req["model"], "claude-sonnet-4-5");
    assert_eq!(req["stream"], true);
    assert_eq!(req["tools"][0]["name"], "play");
    assert!(req["tools"][0]["input_schema"].is_object());

    let mut parser = AnthropicStreamParser::new(false);
    let stream = concat!(
        "event: content_block_start\ndata: {\"type\":\"content_block_start\",\"index\":0,\"content_block\":{\"type\":\"thinking\",\"thinking\":\"\"}}\n\n",
        "event: content_block_delta\ndata: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"thinking_delta\",\"thinking\":\"hmm\"}}\n\n",
        "event: content_block_stop\ndata: {\"type\":\"content_block_stop\",\"index\":0}\n\n",
        "event: content_block_start\ndata: {\"type\":\"content_block_start\",\"index\":1,\"content_block\":{\"type\":\"text\",\"text\":\"\"}}\n\n",
        "event: content_block_delta\ndata: {\"type\":\"content_block_delta\",\"index\":1,\"delta\":{\"type\":\"text_delta\",\"text\":\"Ставлю [[Muse|Мьюз]]\"}}\n\n",
        "event: content_block_stop\ndata: {\"type\":\"content_block_stop\",\"index\":1}\n\n",
        "event: content_block_start\ndata: {\"type\":\"content_block_start\",\"index\":2,\"content_block\":{\"type\":\"tool_use\",\"id\":\"t1\",\"name\":\"play\",\"input\":{}}}\n\n",
        "event: content_block_delta\ndata: {\"type\":\"content_block_delta\",\"index\":2,\"delta\":{\"type\":\"input_json_delta\",\"partial_json\":\"{\\\"query\\\":\\\"Muse\\\"}\"}}\n\n",
        "event: content_block_stop\ndata: {\"type\":\"content_block_stop\",\"index\":2}\n\n",
        "event: message_stop\ndata: {\"type\":\"message_stop\"}\n\n"
    );

    let events = parser.push(stream.as_bytes());
    assert_eq!(
        events,
        vec![
            ChatEvent::Say {
                text: "Ставлю ".into(),
                spoken: None,
            },
            ChatEvent::Say {
                text: "Muse".into(),
                spoken: Some("Мьюз".into()),
            },
            ChatEvent::Action {
                name: "play".into(),
                args: json!({"query": "Muse"}),
            },
            ChatEvent::Done,
        ]
    );

    let mut err_parser = AnthropicStreamParser::new(false);
    let err_stream = "event: error\ndata: {\"type\":\"error\",\"error\":{\"type\":\"overloaded_error\",\"message\":\"Overloaded\"}}\n\n";
    assert_eq!(
        err_parser.push(err_stream.as_bytes()),
        vec![ChatEvent::error("overloaded_error")]
    );
}

#[test]
fn openai_handles_null_error_empty_finish_reason_and_unindexed_tools() {
    let mut parser = OpenAiStreamParser::new(false);
    let stream = concat!(
        "data: {\"error\":null,\"choices\":[{\"delta\":{\"content\":\"Ок\"},\"finish_reason\":\"\"}]}\n\n",
        "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"id\":\"c1\",\"function\":{\"name\":\"pause\",\"arguments\":\"{}\"}}]},\"finish_reason\":\"\"}]}\n\n",
        "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"id\":\"c2\",\"function\":{\"name\":\"like\",\"arguments\":\"{}\"}}]},\"finish_reason\":\"tool_calls\"}]}\n\n",
        "data: [DONE]"
    );
    let mut events = parser.push(stream.as_bytes());
    events.extend(parser.finish());
    assert_eq!(
        events,
        vec![
            ChatEvent::Say {
                text: "Ок".into(),
                spoken: None,
            },
            ChatEvent::Action {
                name: "pause".into(),
                args: json!({}),
            },
            ChatEvent::Action {
                name: "like".into(),
                args: json!({}),
            },
            ChatEvent::Done,
        ]
    );
}

#[test]
fn anthropic_uses_initial_tool_input_and_flushes_trailing_eof_frame() {
    let mut parser = AnthropicStreamParser::new(false);
    let stream = concat!(
        "event: content_block_start\ndata: {\"type\":\"content_block_start\",\"index\":0,\"content_block\":{\"type\":\"tool_use\",\"id\":\"t1\",\"name\":\"play\",\"input\":{\"query\":\"Daft Punk\"}}}\n\n",
        "event: content_block_stop\ndata: {\"type\":\"content_block_stop\",\"index\":0}"
    );
    let mut events = parser.push(stream.as_bytes());
    events.extend(parser.finish());
    assert_eq!(
        events,
        vec![
            ChatEvent::Action {
                name: "play".into(),
                args: json!({"query": "Daft Punk"}),
            },
            ChatEvent::Done,
        ]
    );
}
