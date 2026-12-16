use crate::common;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use common::chat::{api_for, blank_body};
use common::sse::{FakeChat, SSE_HEAD, Step, http_reply};
use scd_voice_agent::chat::{Ahead, Patience, exchange, starts_ahead};
use serde_json::json;
use tokio::sync::{Notify, mpsc};
use tokio_util::sync::CancellationToken;
use voice_chat::ChatEvent;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ahead_holds_adopts_and_drops_cleanly_over_fake_chat() {
    assert!(starts_ahead("как дела", true, false));
    assert!(!starts_ahead("как дела", false, false));
    assert!(!starts_ahead("как дела", true, true));
    assert!(!starts_ahead("   ", true, false));

    let dir = tempfile::tempdir().unwrap();
    let gate = Arc::new(Notify::new());
    let dropped_ready = Arc::new(Notify::new());
    let dropped_closed = Arc::new(Notify::new());
    let server = FakeChat::start(vec![
        vec![
            Step::send(SSE_HEAD),
            Step::sse("say", &json!({ "text": "При" })),
            Step::Gate(gate.clone()),
            Step::sse("say", &json!({ "text": "вет!" })),
            Step::sse("done", &json!({})),
        ],
        vec![
            Step::send(SSE_HEAD),
            Step::sse("say", &json!({ "text": "Не надо" })),
            Step::Sent(dropped_ready.clone()),
            Step::Hold(dropped_closed.clone()),
        ],
        http_reply(
            "503 Service Unavailable",
            "application/json",
            r#"{"statusCode":503,"code":"voice_busy"}"#,
        ),
    ])
    .await;
    let api = api_for(dir.path(), &server.base);
    let rt = tokio::runtime::Handle::current();

    let ahead = Ahead::default();
    let api1 = api.clone();
    ahead.start(
        &rt,
        "a1".into(),
        move |tx| async move {
            exchange(
                &api1,
                &blank_body(&[]),
                Patience::default(),
                CancellationToken::new(),
                |e| {
                    let _ = tx.send(e);
                },
            )
            .await
        },
        || {},
    );
    server.wait_hit(1).await;
    let adopted = ahead.take("a1").unwrap();
    let (tx, mut rx) = mpsc::unbounded_channel();
    let task = tokio::spawn(async move { adopted.run(tx).await });
    let first = tokio::time::timeout(Duration::from_secs(30), rx.recv())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        first,
        ChatEvent::Say {
            text: "При".into(),
            spoken: None,
        }
    );
    gate.notify_one();
    assert_eq!(task.await.unwrap(), Ok(()));
    let mut rest_events = Vec::new();
    while let Some(event) = tokio::time::timeout(Duration::from_secs(30), rx.recv())
        .await
        .unwrap()
    {
        rest_events.push(event);
    }
    assert_eq!(
        rest_events,
        [
            ChatEvent::Say {
                text: "вет!".into(),
                spoken: None,
            },
            ChatEvent::Done,
        ]
    );

    let cancelled = Arc::new(AtomicBool::new(false));
    let tok = CancellationToken::new();
    let tok_cancel = tok.clone();
    let flag = cancelled.clone();
    let api2 = api.clone();
    ahead.start(
        &rt,
        "a2".into(),
        move |tx| async move {
            exchange(&api2, &blank_body(&[]), Patience::default(), tok, |e| {
                let _ = tx.send(e);
            })
            .await
        },
        move || {
            flag.store(true, Ordering::SeqCst);
            tok_cancel.cancel();
        },
    );
    server.wait_hit(2).await;
    tokio::time::timeout(Duration::from_secs(30), dropped_ready.notified())
        .await
        .unwrap();
    ahead.keep_only("a2");
    assert!(!cancelled.load(Ordering::SeqCst));
    ahead.drop_id("a2");
    assert!(cancelled.load(Ordering::SeqCst));
    assert!(ahead.take("a2").is_none());
    assert!(
        tokio::time::timeout(Duration::from_secs(30), dropped_closed.notified())
            .await
            .is_ok()
    );

    let cancelled = Arc::new(AtomicBool::new(false));
    let flag = cancelled.clone();
    let api3 = api.clone();
    ahead.start(
        &rt,
        "a3".into(),
        move |tx| async move {
            exchange(
                &api3,
                &blank_body(&[]),
                Patience::default(),
                CancellationToken::new(),
                |e| {
                    let _ = tx.send(e);
                },
            )
            .await
        },
        move || flag.store(true, Ordering::SeqCst),
    );
    server.wait_hit(3).await;
    ahead.keep_only("other");
    assert!(cancelled.load(Ordering::SeqCst));
    assert!(ahead.take("a3").is_none());
}
