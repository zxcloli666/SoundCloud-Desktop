use crate::common;

use std::sync::atomic::Ordering;

use common::session::fixture;
use common::sse::{SSE_HEAD, Step, http_reply};
use scd_voice_agent::chat::{CHAT_REST_MS, TurnStatus};
use serde_json::json;
use voice_engine::{HeardEvent, Source};

fn unavailable() -> Vec<Step> {
    http_reply(
        "503 Service Unavailable",
        "application/json",
        r#"{"statusCode":503,"code":"voice_busy"}"#,
    )
}

fn limited() -> Vec<Step> {
    http_reply(
        "429 Too Many Requests",
        "application/json",
        r#"{"statusCode":429,"code":"voice_chat_limited"}"#,
    )
}

fn answer(text: &str) -> Vec<Step> {
    vec![
        Step::send(SSE_HEAD),
        Step::sse("say", &json!({ "text": text })),
        Step::sse("done", &json!({})),
    ]
}

fn heard(id: &str) -> HeardEvent {
    HeardEvent {
        id: id.into(),
        source: Source::Button,
        heard: "привет".into(),
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unavailable_chat_rests_for_thirty_seconds_and_turns_fail_fast_with_its_code() {
    let fx = fixture(vec![unavailable(), answer("Снова тут.")]).await;
    let first = fx.say("a", "привет").await;
    assert_eq!(first.end.status, TurnStatus::Failed("unavailable".into()));
    assert_eq!(fx.server.count(), 1);
    assert!(fx.session.resting());

    let second = fx.say("b", "ещё раз").await;
    assert_eq!(second.end.status, TurnStatus::Failed("unavailable".into()));
    assert_eq!(fx.server.count(), 1);

    fx.advance(CHAT_REST_MS - 1);
    assert!(fx.session.resting());
    fx.advance(1);
    assert!(!fx.session.resting());
    let third = fx.say("c", "уже можно").await;
    assert_eq!(third.end.status, TurnStatus::Ok);
    assert_eq!(fx.server.count(), 2);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_rate_limit_does_not_rest_the_chat() {
    let fx = fixture(vec![limited(), answer("Теперь да.")]).await;
    let first = fx.say("a", "привет").await;
    assert_eq!(first.end.status, TurnStatus::Failed("rate_limited".into()));
    assert!(!fx.session.resting());
    let second = fx.say("b", "ещё").await;
    assert_eq!(second.end.status, TurnStatus::Ok);
    assert_eq!(fx.server.count(), 2);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_refusal_of_a_chat_that_was_dropped_does_not_rest_the_chat() {
    let fx = fixture(vec![unavailable(), answer("Привет!")]).await;
    fx.session.start_ahead(&heard("x"));
    fx.server.wait_hit(1).await;
    fx.session.drop_ahead("x");
    assert!(!fx.session.resting());
    let turn = fx.say("y", "привет").await;
    assert_eq!(turn.end.status, TurnStatus::Ok);
    assert_eq!(fx.server.count(), 2);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_refusal_of_a_chat_the_turn_took_fails_the_turn_and_rests_the_chat() {
    let fx = fixture(vec![unavailable()]).await;
    fx.session.start_ahead(&heard("z"));
    fx.server.wait_hit(1).await;
    let turn = fx.say("z", "привет").await;
    assert_eq!(turn.end.status, TurnStatus::Failed("unavailable".into()));
    assert!(fx.session.resting());
    assert_eq!(fx.server.count(), 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_chat_is_on_only_for_llm_and_star() {
    let fx = fixture(Vec::new()).await;
    assert!(fx.session.chat_on());
    fx.star.store(false, Ordering::SeqCst);
    assert!(!fx.session.chat_on());
    fx.star.store(true, Ordering::SeqCst);
    fx.started
        .voice
        .patch(serde_json::from_value(json!({ "llm": false })).unwrap())
        .unwrap();
    assert!(!fx.session.chat_on());
}
