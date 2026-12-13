use crate::common;

use std::sync::Arc;

use common::session::fixture;
use common::sse::{SSE_HEAD, Step};
use scd_voice_agent::chat::{DIALOG_TTL_MS, TurnStatus, UNANSWERED_MS};
use serde_json::{Value, json};
use tokio::sync::Notify;

fn held(closed: &Arc<Notify>) -> Vec<Step> {
    vec![Step::send(SSE_HEAD), Step::Hold(closed.clone())]
}

fn answer(text: &str) -> Vec<Step> {
    vec![
        Step::send(SSE_HEAD),
        Step::sse("say", &json!({ "text": text })),
        Step::sse("done", &json!({})),
    ]
}

async fn cut_off_first_turn(rounds: Vec<Vec<Step>>) -> common::session::Fixture {
    let fx = fixture(rounds).await;
    let session = fx.session.clone();
    let first = tokio::spawn({
        let session = session.clone();
        let mut cmd = common::chat::command("none", "включи психосис", false);
        cmd.id = "u1".into();
        async move {
            let mut stack = scd_voice_agent::Stack::default();
            session.run_step_async(&cmd, &mut stack).await
        }
    });
    fx.server.wait_hit(1).await;
    session.stop("u1");
    let step = first.await.unwrap();
    assert_eq!(step.end.status, TurnStatus::Cancelled);
    fx
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_phrase_cut_off_before_any_answer_goes_to_the_model_with_the_next_one() {
    let closed = Arc::new(Notify::new());
    let fx = cut_off_first_turn(vec![held(&closed), answer("Включаю.")]).await;
    fx.advance(UNANSWERED_MS - 1);
    let second = fx.say("u2", "гот раша").await;
    assert_eq!(second.end.status, TurnStatus::Ok);
    assert_eq!(
        fx.server.hits()[1].json()["text"],
        "включи психосис\nгот раша"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_phrase_cut_off_long_ago_is_not_repeated() {
    let closed = Arc::new(Notify::new());
    let fx = cut_off_first_turn(vec![held(&closed), answer("Включаю.")]).await;
    fx.advance(UNANSWERED_MS + 1);
    fx.say("u2", "гот раша").await;
    assert_eq!(fx.server.hits()[1].json()["text"], "гот раша");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_dialog_goes_with_the_next_request_and_lives_thirty_minutes() {
    let fx = fixture(vec![
        answer("Привет!"),
        answer("Хорошо."),
        answer("Снова привет."),
    ])
    .await;
    fx.say("d1", "как дела").await;
    fx.advance(1_000);
    fx.say("d2", "что нового").await;
    assert_eq!(
        fx.server.hits()[1].json()["history"],
        json!([
            { "role": "user", "text": "как дела" },
            { "role": "assistant", "text": "Привет!" },
        ])
    );
    fx.advance(DIALOG_TTL_MS + 1);
    fx.say("d3", "ты тут").await;
    assert_eq!(
        fx.server.hits()[2].json()["history"],
        Value::Array(Vec::new())
    );
}
