use crate::common;

use std::time::Duration;

use common::chat::{api_for, blank_body, ran_of};
use common::sse::{FakeChat, SSE_HEAD, Step};
use scd_voice_agent::VoiceToolMark;
use scd_voice_agent::chat::{
    ChatRequest, LAST_EVENT_WAIT, MAX_ACTIONS, MAX_ROUNDS, Patience, TurnHooks, TurnStatus,
    exchange, run_turn,
};
use serde_json::json;
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;
use voice_chat::ChatEvent;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn rounds_multi_turn_readings_and_caps_work_through_fake_chat() {
    let dir = tempfile::tempdir().unwrap();
    let server = FakeChat::start(vec![
        vec![
            Step::send(SSE_HEAD),
            Step::sse(
                "action",
                &json!({ "name": "search", "args": { "query": "x" } }),
            ),
            Step::sse("say", &json!({ "text": "Ищу " })),
            Step::sse("say", &json!({ "text": "6ix9ine", "spoken": "Сикс Найн" })),
            Step::sse("done", &json!({})),
        ],
        vec![
            Step::send(SSE_HEAD),
            Step::sse("say", &json!({ "text": "Psychosis", "spoken": "Психосис" })),
            Step::sse("say", &json!({ "text": " нашёлся." })),
            Step::sse("done", &json!({})),
        ],
    ])
    .await;
    let api = api_for(dir.path(), &server.base);
    let end = run_turn(TurnHooks {
        id: "t1".into(),
        speak: true,
        rounds: MAX_ROUNDS,
        token: CancellationToken::new(),
        body: blank_body,
        send: |req: ChatRequest, tx: mpsc::UnboundedSender<ChatEvent>| {
            let api = api.clone();
            async move {
                exchange(
                    &api,
                    &req.body,
                    Patience::default(),
                    CancellationToken::new(),
                    |e| {
                        let _ = tx.send(e);
                    },
                )
                .await
            }
        },
        act: |name: String, _| async move { Some(ran_of(&name, name == "search")) },
        on_say: |_: &str| {},
        on_mark: |_: &VoiceToolMark| {},
    })
    .await;
    assert_eq!(end.status, TurnStatus::Ok);
    assert_eq!(end.say, "Ищу 6ix9ine Psychosis нашёлся.");
    assert_eq!(
        end.kept.as_deref(),
        Some("Ищу [[6ix9ine|Сикс Найн]] [[Psychosis|Психосис]] нашёлся.")
    );
    assert_eq!(server.count(), 2);
    assert_eq!(
        server.hits()[1].json()["results"].as_array().unwrap().len(),
        1
    );

    let repeat_round = vec![
        Step::send(SSE_HEAD),
        Step::sse("action", &json!({ "name": "search", "args": {} })),
        Step::sse("done", &json!({})),
    ];
    let cap_server = FakeChat::start(vec![repeat_round; MAX_ROUNDS + 2]).await;
    let cap_api = api_for(dir.path(), &cap_server.base);
    let end = run_turn(TurnHooks {
        id: "t2".into(),
        speak: false,
        rounds: MAX_ROUNDS,
        token: CancellationToken::new(),
        body: blank_body,
        send: |req: ChatRequest, tx: mpsc::UnboundedSender<ChatEvent>| {
            let api = cap_api.clone();
            async move {
                exchange(
                    &api,
                    &req.body,
                    Patience::default(),
                    CancellationToken::new(),
                    |e| {
                        let _ = tx.send(e);
                    },
                )
                .await
            }
        },
        act: |name: String, _| async move { Some(ran_of(&name, true)) },
        on_say: |_: &str| {},
        on_mark: |_: &VoiceToolMark| {},
    })
    .await;
    assert_eq!(end.status, TurnStatus::Ok);
    assert_eq!(cap_server.count(), MAX_ROUNDS);

    let mut spam = vec![Step::send(SSE_HEAD)];
    for i in 0..(MAX_ACTIONS + 2) {
        let name = if i == 0 { "search" } else { "next" };
        spam.push(Step::sse("action", &json!({ "name": name, "args": {} })));
    }
    spam.push(Step::sse("done", &json!({})));
    let spam_server = FakeChat::start(vec![
        spam,
        vec![Step::send(SSE_HEAD), Step::sse("done", &json!({}))],
    ])
    .await;
    let spam_api = api_for(dir.path(), &spam_server.base);
    let end = run_turn(TurnHooks {
        id: "t3".into(),
        speak: false,
        rounds: MAX_ROUNDS,
        token: CancellationToken::new(),
        body: blank_body,
        send: |req: ChatRequest, tx: mpsc::UnboundedSender<ChatEvent>| {
            let api = spam_api.clone();
            async move {
                exchange(
                    &api,
                    &req.body,
                    Patience::default(),
                    CancellationToken::new(),
                    |e| {
                        let _ = tx.send(e);
                    },
                )
                .await
            }
        },
        act: |name: String, _| async move { Some(ran_of(&name, name == "search")) },
        on_say: |_: &str| {},
        on_mark: |_: &VoiceToolMark| {},
    })
    .await;
    assert_eq!(end.status, TurnStatus::Ok);
    assert_eq!(end.marks.len(), MAX_ACTIONS);
    let results = spam_server.hits()[1].json()["results"]
        .as_array()
        .unwrap()
        .clone();
    assert_eq!(results.len(), MAX_ACTIONS + 2);
    assert_eq!(results[MAX_ACTIONS]["result"]["reason"], "too_many");
    assert_eq!(results[MAX_ACTIONS + 1]["result"]["reason"], "too_many");
}

#[tokio::test(start_paused = true)]
async fn last_event_wait_fails_after_five_seconds_or_accepts_late_done() {
    assert_eq!(LAST_EVENT_WAIT, Duration::from_secs(5));
    let start = tokio::time::Instant::now();
    let end = run_turn(TurnHooks {
        id: "w1".into(),
        speak: false,
        rounds: 1,
        token: CancellationToken::new(),
        body: blank_body,
        send: |_: ChatRequest, tx: mpsc::UnboundedSender<ChatEvent>| async move {
            let _ = tx.send(ChatEvent::Say {
                text: "Ну".into(),
                spoken: None,
            });
            let _hold = tx;
            tokio::spawn(async move {
                tokio::time::sleep(Duration::from_secs(10)).await;
                drop(_hold);
            });
            Ok(())
        },
        act: |name: String, _| async move { Some(ran_of(&name, false)) },
        on_say: |_: &str| {},
        on_mark: |_: &VoiceToolMark| {},
    })
    .await;
    assert_eq!(end.status, TurnStatus::Failed("failed".into()));
    assert_eq!(end.say, "Ну");
    assert!(start.elapsed() >= LAST_EVENT_WAIT);

    let end = run_turn(TurnHooks {
        id: "w2".into(),
        speak: false,
        rounds: 1,
        token: CancellationToken::new(),
        body: blank_body,
        send: |_: ChatRequest, tx: mpsc::UnboundedSender<ChatEvent>| async move {
            let _ = tx.send(ChatEvent::Say {
                text: "Готово.".into(),
                spoken: None,
            });
            tokio::spawn(async move {
                tokio::time::sleep(Duration::from_secs(3)).await;
                let _ = tx.send(ChatEvent::Done);
            });
            Ok(())
        },
        act: |name: String, _| async move { Some(ran_of(&name, false)) },
        on_say: |_: &str| {},
        on_mark: |_: &VoiceToolMark| {},
    })
    .await;
    assert_eq!(end.status, TurnStatus::Ok);
    assert_eq!(end.say, "Готово.");
}
