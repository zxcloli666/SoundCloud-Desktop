use crate::common;

use std::sync::Arc;

use common::chat::{api_for, api_json, body_of};
use common::sse::{FakeChat, SSE_HEAD, Step, http_reply};
use scd_voice_agent::chat::{Patience, Refused, exchange};
use serde_json::json;
use tokio::sync::Notify;
use tokio_util::sync::CancellationToken;
use voice_chat::{ChatBody, ChatEvent};

fn body() -> ChatBody {
    body_of("сделай потише", &[])
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn events_stream_live_with_headers_and_body_over_real_api_stream() {
    let dir = tempfile::tempdir().unwrap();
    let gate = Arc::new(Notify::new());
    let hold = Arc::new(Notify::new());
    let server = FakeChat::start(vec![vec![
        Step::send(SSE_HEAD),
        Step::sse(
            "action",
            &json!({ "name": "volume", "args": { "mode": "set", "value": 40 } }),
        ),
        Step::send(": keepalive\n\n"),
        Step::sse("say", &json!({ "text": "Сделала " })),
        Step::Gate(gate.clone()),
        Step::send("event: say\ndata: {\"text\":"),
        Step::send("\"потише.\",\"spoken\":\"потише.\"}\n\n"),
        Step::sse("done", &json!({})),
        Step::Hold(hold),
    ]])
    .await;
    let api = api_for(dir.path(), &server.base);
    let sent = body();
    let seen = Arc::new(std::sync::Mutex::new(Vec::new()));
    let seen_cb = seen.clone();
    let open_gate = gate.clone();
    let token = CancellationToken::new();
    let res = exchange(&api, &sent, Patience::default(), token, move |event| {
        if matches!(&event, ChatEvent::Say { text, .. } if text == "Сделала ") {
            open_gate.notify_one();
        }
        seen_cb.lock().unwrap().push(event);
    })
    .await;
    assert_eq!(res, Ok(()));
    assert_eq!(
        *seen.lock().unwrap(),
        vec![
            ChatEvent::Action {
                name: "volume".into(),
                args: json!({ "mode": "set", "value": 40 }),
            },
            ChatEvent::Say {
                text: "Сделала ".into(),
                spoken: None,
            },
            ChatEvent::Say {
                text: "потише.".into(),
                spoken: Some("потише.".into()),
            },
            ChatEvent::Done,
        ]
    );
    let hit = &server.hits()[0];
    assert_eq!(hit.method, "POST");
    assert_eq!(hit.path, "/voice/chat");
    assert_eq!(hit.header("x-session-id"), Some("tok"));
    assert_eq!(hit.header("accept"), Some("text/event-stream"));
    assert_eq!(hit.header("content-type"), Some("application/json"));
    assert_eq!(hit.json(), serde_json::to_value(&sent).unwrap());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn eof_and_server_error_and_quiet_map_correctly() {
    let dir = tempfile::tempdir().unwrap();
    let hold = Arc::new(Notify::new());
    let server = FakeChat::start(vec![
        vec![
            Step::send(SSE_HEAD),
            Step::sse("quiet", &json!({})),
            Step::sse("done", &json!({})),
        ],
        vec![
            Step::send(SSE_HEAD),
            Step::sse("say", &json!({ "text": "Ну " })),
        ],
        vec![
            Step::send(SSE_HEAD),
            Step::sse("say", &json!({ "text": "Ну " })),
            Step::sse("error", &json!({ "code": "deadline" })),
            Step::sse("say", &json!({ "text": "поздно" })),
            Step::Hold(hold),
        ],
    ])
    .await;
    let api = api_for(dir.path(), &server.base);
    let mut events = Vec::new();
    let res = exchange(
        &api,
        &body(),
        Patience::default(),
        CancellationToken::new(),
        |e| events.push(e),
    )
    .await;
    assert_eq!(res, Ok(()));
    assert_eq!(events, [ChatEvent::Quiet, ChatEvent::Done]);

    events.clear();
    let res = exchange(
        &api,
        &body(),
        Patience::default(),
        CancellationToken::new(),
        |e| events.push(e),
    )
    .await;
    assert_eq!(res, Ok(()));
    assert_eq!(
        events,
        [
            ChatEvent::Say {
                text: "Ну ".into(),
                spoken: None,
            },
            ChatEvent::error("network"),
        ]
    );

    events.clear();
    let res = exchange(
        &api,
        &body(),
        Patience::default(),
        CancellationToken::new(),
        |e| events.push(e),
    )
    .await;
    assert_eq!(res, Ok(()));
    assert_eq!(
        events,
        [
            ChatEvent::Say {
                text: "Ну ".into(),
                spoken: None,
            },
            ChatEvent::error("deadline"),
        ]
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn http_refusals_and_non_sse_answers_map_to_codes() {
    let dir = tempfile::tempdir().unwrap();
    let cases = vec![
        (
            "403 Forbidden",
            "application/json",
            api_json(403, Some("star_required")),
            "star_required",
        ),
        (
            "429 Too Many Requests",
            "application/json",
            api_json(429, Some("voice_chat_limited")),
            "rate_limited",
        ),
        (
            "401 Unauthorized",
            "application/json",
            api_json(401, None),
            "session",
        ),
        (
            "400 Bad Request",
            "application/json",
            api_json(400, Some("voice_chat_invalid")),
            "bad_request",
        ),
        (
            "503 Service Unavailable",
            "application/json",
            api_json(503, Some("voice_busy")),
            "unavailable",
        ),
        ("200 OK", "text/html", "<html>oops</html>".into(), "network"),
        (
            "403 Forbidden",
            "text/html",
            "<html>denied</html>".into(),
            "network",
        ),
    ];
    for (status, kind, text, expected) in cases {
        let server = FakeChat::start(vec![http_reply(status, kind, &text)]).await;
        let api = api_for(dir.path(), &server.base);
        let mut events = Vec::new();
        let res = exchange(
            &api,
            &body(),
            Patience::default(),
            CancellationToken::new(),
            |e| events.push(e),
        )
        .await;
        assert_eq!(res, Err(Refused::new(expected)), "{status} {kind}");
        assert!(events.is_empty());
    }
}
