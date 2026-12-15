use crate::common;

use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use common::chat::{SinkLog, api_for};
use common::port::fake;
use common::sse::{FakeChat, SSE_HEAD, Step};
use scd_voice_agent::chat::{
    CHAT_REST_MS, ChatSession, LiveReply, Patience, REPLY_THROTTLE, Rest, SessionDeps, TurnStatus,
};
use scd_voice_agent::{Island, Shown, Stack, VoiceChat, VoiceIsland, VoiceReply};
use serde_json::json;
use tokio::sync::Notify;
use voice_engine::{CommandEvent, HeardEvent, Source};

#[tokio::test(start_paused = true)]
async fn rest_fails_fast_for_thirty_seconds_and_reply_throttle_limits_writes() {
    assert_eq!(CHAT_REST_MS, 30_000);
    let t0 = 1_000_000;
    for code in ["network", "unavailable"] {
        let mut rest = Rest::default();
        rest.note_failure(code, t0);
        assert_eq!(rest.resting(t0), Some(code));
        assert_eq!(rest.resting(t0 + CHAT_REST_MS - 1), Some(code));
        assert_eq!(rest.resting(t0 + CHAT_REST_MS), None);
    }
    for code in ["star_required", "rate_limited", "session", "bad_request"] {
        let mut rest = Rest::default();
        rest.note_failure(code, t0);
        assert_eq!(rest.resting(t0), None, "{code}");
    }

    let dir = tempfile::tempdir().unwrap();
    let slot = Arc::new(Mutex::new(None));
    let grab = slot.clone();
    let started = common::start_with(dir.path(), sc_settings::Language::Ru, move |builder| {
        *grab.lock().unwrap() = Some(builder.slice("test.reply", VoiceReply::default()));
        None
    });
    let reply_slice = slot.lock().unwrap().take().unwrap();
    let version = || started.app.snapshot(&["test.reply".into()]).slices[0].version;
    let live = LiveReply::new(Shown::new(reply_slice), tokio::runtime::Handle::current());

    live.open("r1", "");
    let after_open = version();
    for _ in 0..20 {
        live.append("r1", "a");
    }
    let mid_writes = version() - after_open;
    assert!(
        mid_writes <= 1,
        "expected throttled writes, got {mid_writes}"
    );
    tokio::time::advance(REPLY_THROTTLE + Duration::from_millis(5)).await;
    tokio::task::yield_now().await;
    assert_eq!(started.slice("test.reply")["text"], "a".repeat(20));

    live.cancel("r1");
    let after_cancel = version();
    live.append("r1", "late");
    live.finish("r1", None);
    tokio::time::advance(REPLY_THROTTLE * 2).await;
    tokio::task::yield_now().await;
    assert_eq!(version(), after_cancel);
    assert_eq!(started.slice("test.reply")["text"], "a".repeat(20));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn session_cancel_mid_stream_leaves_no_slice_writes_after_cancel() {
    let dir = tempfile::tempdir().unwrap();
    let closed = Arc::new(Notify::new());
    let server = FakeChat::start(vec![vec![
        Step::send(SSE_HEAD),
        Step::sse("say", &json!({ "text": "Начало " })),
        Step::Hold(closed.clone()),
    ]])
    .await;
    let slots = Arc::new(Mutex::new(None));
    let grab = slots.clone();
    let started = common::start_with(dir.path(), sc_settings::Language::Ru, move |builder| {
        let island = builder.slice("t.island", VoiceIsland::default());
        let reply = builder.slice("t.reply", VoiceReply::default());
        let chat = builder.slice("t.chat", VoiceChat::default());
        *grab.lock().unwrap() = Some((island, reply, chat));
        None
    });
    let (island_s, reply_s, chat_s) = slots.lock().unwrap().take().unwrap();
    let island = Island::new(
        island_s,
        tokio::runtime::Handle::current(),
        Arc::new(|| common::NOW),
        Arc::new(|| {}),
    );
    let sink = Arc::new(SinkLog::default());
    let session = Arc::new(ChatSession::new(SessionDeps {
        api: api_for(dir.path(), &server.base),
        voice: started.voice.clone(),
        port: fake(),
        sink: sink.clone(),
        island,
        reply: Shown::new(reply_s),
        chat: Shown::new(chat_s),
        star: Arc::new(AtomicBool::new(true)),
        patience: Patience::default(),
        rt: tokio::runtime::Handle::current(),
    }));

    let cmd = CommandEvent {
        id: "cancel-1".into(),
        source: Source::Button,
        heard: "расскажи".into(),
        normalized: "расскажи".into(),
        intent: "none",
        kind_hint: None,
        number: None,
        decision: None,
        chatless: false,
        candidates: Vec::new(),
        group: None,
        step: None,
        steps: None,
    };
    let s2 = session.clone();
    let run = tokio::spawn(async move {
        let mut stack = Stack::default();
        s2.run_step_async(&cmd, &mut stack).await
    });

    let deadline = std::time::Instant::now() + Duration::from_secs(30);
    while started.slice("t.reply")["text"] != "Начало " {
        assert!(
            std::time::Instant::now() < deadline,
            "never saw first delta"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }

    session.stop("cancel-1");
    let v_after = started.app.snapshot(&["t.reply".into()]).slices[0].version;
    let step = tokio::time::timeout(Duration::from_secs(30), run)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(step.end.status, TurnStatus::Cancelled);
    assert!(
        tokio::time::timeout(Duration::from_secs(30), closed.notified())
            .await
            .is_ok()
    );
    assert_eq!(
        started.app.snapshot(&["t.reply".into()]).slices[0].version,
        v_after
    );
    assert_eq!(started.slice("t.chat")["busy"], false);

    let heard = HeardEvent {
        id: "ahead-x".into(),
        source: Source::Button,
        heard: "привет".into(),
    };
    session.start_ahead(&heard);
    session.drop_ahead("ahead-x");
    session.shutdown();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn typed_turn_opens_chat_with_speak_matching_replies_setting() {
    let dir = tempfile::tempdir().unwrap();
    let server = FakeChat::start(vec![
        vec![
            Step::send(SSE_HEAD),
            Step::sse("say", &json!({ "text": "Привет!" })),
            Step::sse("done", &json!({})),
        ],
        vec![
            Step::send(SSE_HEAD),
            Step::sse("say", &json!({ "text": "Тихо." })),
            Step::sse("done", &json!({})),
        ],
    ])
    .await;
    let slots = Arc::new(Mutex::new(None));
    let grab = slots.clone();
    let started = common::start_with(dir.path(), sc_settings::Language::Ru, move |builder| {
        let island = builder.slice("t.island", VoiceIsland::default());
        let reply = builder.slice("t.reply", VoiceReply::default());
        let chat = builder.slice("t.chat", VoiceChat::default());
        *grab.lock().unwrap() = Some((island, reply, chat));
        None
    });
    let (island_s, reply_s, chat_s) = slots.lock().unwrap().take().unwrap();
    let island = Island::new(
        island_s,
        tokio::runtime::Handle::current(),
        Arc::new(|| common::NOW),
        Arc::new(|| {}),
    );
    let sink = Arc::new(SinkLog::default());
    let session = ChatSession::new(SessionDeps {
        api: api_for(dir.path(), &server.base),
        voice: started.voice.clone(),
        port: fake(),
        sink: sink.clone(),
        island,
        reply: Shown::new(reply_s),
        chat: Shown::new(chat_s),
        star: Arc::new(AtomicBool::new(true)),
        patience: Patience::default(),
        rt: tokio::runtime::Handle::current(),
    });

    let typed = |id: &str| CommandEvent {
        id: id.into(),
        source: Source::Typed,
        heard: "привет".into(),
        normalized: "привет".into(),
        intent: "none",
        kind_hint: None,
        number: None,
        decision: None,
        chatless: false,
        candidates: Vec::new(),
        group: None,
        step: None,
        steps: None,
    };

    let mut stack = Stack::default();
    let first = session.run_step_async(&typed("typed-1"), &mut stack).await;
    assert_eq!(first.end.status, TurnStatus::Ok);

    started
        .app
        .dispatch("voice.patch", json!({ "speak": { "replies": false } }))
        .await
        .unwrap();
    let second = session.run_step_async(&typed("typed-2"), &mut stack).await;
    assert_eq!(second.end.status, TurnStatus::Ok);

    let events = sink.0.lock().unwrap().clone();
    assert!(events.contains(&("typed-1".into(), "open:true".into())));
    assert!(events.contains(&("typed-2".into(), "open:false".into())));

    let seen = server.hits();
    assert_eq!(seen.len(), 2);
    assert_eq!(seen[0].json()["quiet"], false);
    assert_eq!(seen[1].json()["quiet"], false);

    session.shutdown();
}
