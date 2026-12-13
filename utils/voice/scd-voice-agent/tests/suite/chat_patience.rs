use crate::common;

use std::sync::Arc;
use std::time::Duration;

use common::chat::{api_for, body_of};
use common::sse::{FakeChat, SSE_HEAD, Step};
use sc_api::Api;
use sc_api::testing::{endpoints, net};
use scd_voice_agent::chat::{
    ANSWER_TIMEOUT, CANCELLED_KEPT, CancelledRing, HOP_TIMEOUT, PRO_HOP_TIMEOUT, Patience, Refused,
    SILENCE_TIMEOUT, chat_call, exchange, spoken,
};
use serde_json::json;
use tokio::sync::Notify;
use tokio_util::sync::CancellationToken;
use voice_chat::{ChatBody, ChatEvent};
use voice_engine::Chat;

fn body() -> ChatBody {
    body_of("сделай потише", &[])
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cancel_mid_stream_closes_connection_and_emits_no_late_events() {
    let dir = tempfile::tempdir().unwrap();
    let closed = Arc::new(Notify::new());
    let server = FakeChat::start(vec![vec![
        Step::send(SSE_HEAD),
        Step::sse("say", &json!({ "text": "Сделала " })),
        Step::Hold(closed.clone()),
    ]])
    .await;
    let api = api_for(dir.path(), &server.base);
    let token = CancellationToken::new();
    let cancel = token.clone();
    let events = Arc::new(std::sync::Mutex::new(Vec::new()));
    let rec = events.clone();
    let res = exchange(&api, &body(), Patience::default(), token, move |event| {
        if matches!(&event, ChatEvent::Say { .. }) {
            cancel.cancel();
        }
        rec.lock().unwrap().push(event);
    })
    .await;
    assert_eq!(res, Ok(()));
    assert_eq!(
        *events.lock().unwrap(),
        vec![
            ChatEvent::Say {
                text: "Сделала ".into(),
                spoken: None,
            },
            ChatEvent::Cancelled,
        ]
    );
    assert!(
        tokio::time::timeout(Duration::from_secs(30), closed.notified())
            .await
            .is_ok()
    );
}

#[tokio::test]
async fn patience_answer_hop_and_silence_timeouts_fire_on_paused_clock() {
    assert_eq!(ANSWER_TIMEOUT, Duration::from_secs(30));
    assert_eq!(HOP_TIMEOUT, Duration::from_secs(8));
    assert_eq!(PRO_HOP_TIMEOUT, Duration::from_secs(20));
    assert_eq!(SILENCE_TIMEOUT, Duration::from_secs(40));
    assert_eq!(Patience::default().hop, HOP_TIMEOUT);
    assert_eq!(Patience::default().pro_hop, PRO_HOP_TIMEOUT);
    let call = chat_call(&body(), Patience::default());
    assert_eq!(call.timeout, Some(HOP_TIMEOUT));
    assert_eq!(call.pro_timeout, Some(PRO_HOP_TIMEOUT));
    assert_eq!(call.stall, Some(SILENCE_TIMEOUT));
    let custom = Patience {
        hop: Duration::from_secs(5),
        pro_hop: Duration::from_secs(17),
        ..Patience::default()
    };
    let custom_call = chat_call(&body(), custom);
    assert_eq!(custom_call.timeout, Some(Duration::from_secs(5)));
    assert_eq!(custom_call.pro_timeout, Some(Duration::from_secs(17)));

    let dir = tempfile::tempdir().unwrap();
    let fresh_api =
        |base: &str| Api::new(net(dir.path()), endpoints(base, base, "http://127.0.0.1:9"));

    let server = FakeChat::start(vec![vec![Step::Hold(Arc::new(Notify::new()))]]).await;
    let hop_api = fresh_api(&server.base);
    let hop_task = tokio::spawn(async move {
        let start = tokio::time::Instant::now();
        let res = exchange(
            &hop_api,
            &body(),
            Patience::default(),
            CancellationToken::new(),
            |_| {},
        )
        .await;
        (res, start.elapsed())
    });
    server.wait_hit(1).await;
    tokio::time::pause();
    let (res, elapsed) = hop_task.await.unwrap();
    assert_eq!(res, Err(Refused::NETWORK));
    assert!(
        elapsed >= HOP_TIMEOUT && elapsed < ANSWER_TIMEOUT,
        "{elapsed:?}"
    );
    tokio::time::resume();

    let server = FakeChat::start(vec![vec![Step::Hold(Arc::new(Notify::new()))]]).await;
    let ans_api = fresh_api(&server.base);
    let ans_patience = Patience {
        hop: Duration::from_secs(60),
        ..Patience::default()
    };
    let ans_task = tokio::spawn(async move {
        let start = tokio::time::Instant::now();
        let res = exchange(
            &ans_api,
            &body(),
            ans_patience,
            CancellationToken::new(),
            |_| {},
        )
        .await;
        (res, start.elapsed())
    });
    server.wait_hit(1).await;
    tokio::time::pause();
    let (res, elapsed) = ans_task.await.unwrap();
    assert_eq!(res, Err(Refused::NETWORK));
    assert!(elapsed >= ANSWER_TIMEOUT, "{elapsed:?}");
    tokio::time::resume();

    let server = FakeChat::start(vec![vec![
        Step::send(SSE_HEAD),
        Step::sse("say", &json!({ "text": "Алло" })),
        Step::Hold(Arc::new(Notify::new())),
    ]])
    .await;
    let first_seen = Arc::new(Notify::new());
    let seen_notify = first_seen.clone();
    let mid_api = fresh_api(&server.base);
    let mid_patience = Patience {
        silence: Duration::from_secs(12),
        ..Patience::default()
    };
    let mid_task = tokio::spawn(async move {
        let mut events = Vec::new();
        let start = tokio::time::Instant::now();
        let res = exchange(
            &mid_api,
            &body(),
            mid_patience,
            CancellationToken::new(),
            |event| {
                if matches!(&event, ChatEvent::Say { .. }) {
                    seen_notify.notify_one();
                }
                events.push(event);
            },
        )
        .await;
        (res, events, start.elapsed())
    });
    first_seen.notified().await;
    tokio::time::pause();
    let (res, events, elapsed) = mid_task.await.unwrap();
    assert_eq!(res, Ok(()));
    assert_eq!(
        events,
        [
            ChatEvent::Say {
                text: "Алло".into(),
                spoken: None,
            },
            ChatEvent::error("network"),
        ]
    );
    assert!(elapsed >= Duration::from_secs(12), "{elapsed:?}");
}

#[test]
fn cancelled_ring_keeps_thirty_two_ids_and_spoken_maps_steps() {
    let ring = CancelledRing::default();
    let (serial, token) = ring.begin("turn").unwrap();
    ring.cancel("turn");
    assert!(token.is_cancelled());
    assert!(ring.begin("turn").is_none());
    assert!(ring.begin("other").is_some());
    ring.end("turn", serial);
    ring.settle("turn");
    assert!(ring.begin("turn").is_some());

    let ring = CancelledRing::default();
    for n in 0..=CANCELLED_KEPT {
        ring.cancel(&format!("t-{n}"));
    }
    assert!(!ring.is_cancelled("t-0"));
    assert!(ring.is_cancelled("t-1"));
    assert!(ring.is_cancelled(&format!("t-{CANCELLED_KEPT}")));

    assert!(matches!(
        spoken(&ChatEvent::Say {
            text: "Psychosis".into(),
            spoken: Some("Психосис".into()),
        }),
        Some(Chat::Text(text)) if text == "Психосис"
    ));
    assert!(matches!(spoken(&ChatEvent::Done), Some(Chat::Close)));
    assert!(matches!(spoken(&ChatEvent::error("x")), Some(Chat::Cut)));
    assert!(spoken(&ChatEvent::Quiet).is_none());
}
