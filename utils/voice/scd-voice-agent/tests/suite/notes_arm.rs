use crate::common;

use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use common::{Started, start};
use sc_settings::Language;
use scd_voice_agent::chat::DISARM;
use serde_json::{Value, json};

async fn call(started: &Started, method: &str) -> Value {
    started.app.dispatch(method, json!(null)).await.unwrap()
}

async fn yield_all() {
    for _ in 0..8 {
        tokio::task::yield_now().await;
    }
}

async fn advance(started: &Started, ms: u64) {
    yield_all().await;
    started.time.fetch_add(ms as i64, Ordering::SeqCst);
    tokio::time::advance(Duration::from_millis(ms)).await;
    yield_all().await;
}

async fn wait_for(what: &str, mut ready: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(30);
    while !ready() {
        assert!(Instant::now() < deadline, "never happened: {what}");
        tokio::task::yield_now().await;
    }
}

fn disarm_until(started: &Started) -> Value {
    started.slice("voice.chat")["disarm_until"].clone()
}

#[tokio::test(start_paused = true)]
async fn arm_sets_disarm_until_and_resets_after_four_seconds() {
    let dir = tempfile::tempdir().unwrap();
    let started = start(dir.path(), Language::En);
    assert_eq!(DISARM, Duration::from_secs(4));
    assert_eq!(disarm_until(&started), json!(null));
    let version = started.version();

    call(&started, "voice.notes_arm").await;
    let expected = common::NOW + DISARM.as_millis() as i64;
    assert_eq!(disarm_until(&started), json!(expected));
    assert_eq!(started.version(), version + 1);

    advance(&started, 3900).await;
    assert_eq!(disarm_until(&started), json!(expected));
    assert_eq!(started.version(), version + 1);

    advance(&started, 100).await;
    wait_for("disarmed after 4 s", || disarm_until(&started).is_null()).await;
    assert_eq!(started.version(), version + 2);

    advance(&started, 5000).await;
    assert_eq!(disarm_until(&started), json!(null));
    assert_eq!(started.version(), version + 2);
}

#[tokio::test(start_paused = true)]
async fn re_arm_at_three_seconds_keeps_armed_until_seven_seconds() {
    let dir = tempfile::tempdir().unwrap();
    let started = start(dir.path(), Language::En);
    let version = started.version();

    call(&started, "voice.notes_arm").await;
    assert_eq!(disarm_until(&started), json!(common::NOW + 4000));
    assert_eq!(started.version(), version + 1);

    advance(&started, 3000).await;
    assert_eq!(disarm_until(&started), json!(common::NOW + 4000));
    assert_eq!(started.version(), version + 1);

    call(&started, "voice.notes_arm").await;
    assert_eq!(disarm_until(&started), json!(common::NOW + 7000));
    assert_eq!(started.version(), version + 2);

    advance(&started, 1000).await;
    assert_eq!(disarm_until(&started), json!(common::NOW + 7000));
    assert_eq!(started.version(), version + 2);

    advance(&started, 2900).await;
    assert_eq!(disarm_until(&started), json!(common::NOW + 7000));
    assert_eq!(started.version(), version + 2);

    advance(&started, 100).await;
    wait_for("disarmed at 7 s", || disarm_until(&started).is_null()).await;
    assert_eq!(started.version(), version + 3);
}

#[tokio::test(start_paused = true)]
async fn clear_resets_disarm_until_and_empties_notes_doc() {
    let dir = tempfile::tempdir().unwrap();
    let started = start(dir.path(), Language::En);
    started.voice.remember_note("первая заметка");
    started.voice.remember_note("вторая заметка");
    started.voice.flush().await.unwrap();
    let version = started.version();

    call(&started, "voice.notes_arm").await;
    assert_eq!(disarm_until(&started), json!(common::NOW + 4000));
    assert_eq!(started.version(), version + 1);

    advance(&started, 1000).await;
    call(&started, "voice.notes_clear").await;
    assert_eq!(disarm_until(&started), json!(null));
    assert!(started.voice.notes().is_empty());
    assert_eq!(started.slice("voice.notes"), json!([]));
    assert_eq!(started.version(), version + 3);

    started.voice.flush().await.unwrap();
    let raw = std::fs::read_to_string(dir.path().join("state/voice-notes.json")).unwrap();
    let doc: Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(doc["value"], json!([]));

    advance(&started, 5000).await;
    assert_eq!(disarm_until(&started), json!(null));
    assert_eq!(started.version(), version + 3);

    call(&started, "voice.notes_clear").await;
    assert_eq!(started.version(), version + 3);
}

#[tokio::test(start_paused = true)]
async fn clear_works_without_arming_and_skips_chat_write() {
    let dir = tempfile::tempdir().unwrap();
    let started = start(dir.path(), Language::En);
    started.voice.remember_note("без подтверждения");
    let version = started.version();

    call(&started, "voice.notes_clear").await;
    assert!(started.voice.notes().is_empty());
    assert_eq!(started.slice("voice.notes"), json!([]));
    assert_eq!(disarm_until(&started), json!(null));
    assert_eq!(started.version(), version + 1);

    started.voice.flush().await.unwrap();
    let raw = std::fs::read_to_string(dir.path().join("state/voice-notes.json")).unwrap();
    let doc: Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(doc["value"], json!([]));
}

#[tokio::test(start_paused = true)]
async fn re_arm_without_clock_change_skips_extra_write_and_restarts_timer() {
    let dir = tempfile::tempdir().unwrap();
    let started = start(dir.path(), Language::En);
    let version = started.version();

    call(&started, "voice.notes_arm").await;
    assert_eq!(disarm_until(&started), json!(common::NOW + 4000));
    assert_eq!(started.version(), version + 1);

    yield_all().await;
    tokio::time::advance(Duration::from_millis(3000)).await;
    yield_all().await;

    call(&started, "voice.notes_arm").await;
    assert_eq!(disarm_until(&started), json!(common::NOW + 4000));
    assert_eq!(started.version(), version + 1);

    yield_all().await;
    tokio::time::advance(Duration::from_millis(1500)).await;
    yield_all().await;
    assert_eq!(disarm_until(&started), json!(common::NOW + 4000));
    assert_eq!(started.version(), version + 1);

    tokio::time::advance(Duration::from_millis(2500)).await;
    wait_for("disarmed after restarted window", || {
        disarm_until(&started).is_null()
    })
    .await;
    assert_eq!(started.version(), version + 2);
}

#[tokio::test(start_paused = true)]
async fn shutdown_cancels_pending_disarm_timer() {
    let dir = tempfile::tempdir().unwrap();
    let started = start(dir.path(), Language::En);
    let version = started.version();

    call(&started, "voice.notes_arm").await;
    assert_eq!(started.version(), version + 1);
    started.voice.shutdown();

    advance(&started, 5000).await;
    assert_eq!(disarm_until(&started), json!(common::NOW + 4000));
    assert_eq!(started.version(), version + 1);
}
