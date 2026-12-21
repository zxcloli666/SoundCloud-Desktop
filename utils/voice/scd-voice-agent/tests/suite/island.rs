use crate::common;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use scd_voice_agent::{
    Island, VoiceChatPhase, VoiceErrorCode, VoiceIsland, VoiceIslandEntity, VoiceIslandItem,
    VoiceIslandView, VoicePhase, VoiceSource,
};
use serde_json::json;

struct Rig {
    island: Island,
    cancels: Arc<AtomicUsize>,
    time: Arc<std::sync::atomic::AtomicI64>,
    started: common::Started,
    _dir: tempfile::TempDir,
}

fn rig() -> Rig {
    let dir = tempfile::tempdir().unwrap();
    let slice = Arc::new(Mutex::new(None));
    let grab = slice.clone();
    let started = common::start_with(dir.path(), sc_settings::Language::En, move |builder| {
        *grab.lock().unwrap() = Some(builder.slice("test.island", VoiceIsland::default()));
        None
    });
    let cancels = Arc::new(AtomicUsize::new(0));
    let counted = cancels.clone();
    let time = started.time.clone();
    let clock = time.clone();
    let island = Island::new(
        slice.lock().unwrap().take().unwrap(),
        tokio::runtime::Handle::current(),
        Arc::new(move || clock.load(Ordering::SeqCst)),
        Arc::new(move || {
            counted.fetch_add(1, Ordering::SeqCst);
        }),
    );
    Rig {
        island,
        cancels,
        time,
        started,
        _dir: dir,
    }
}

fn done() -> VoiceIslandView {
    VoiceIslandView::Done {
        id: "a".into(),
        heard: "дальше".into(),
        items: vec![VoiceIslandItem {
            intent: scd_voice_agent::VoiceIntent::Next,
            entity: None,
            display: "Дальше".into(),
        }],
        undo: true,
        at: 0,
    }
}

fn entity(name: &str) -> VoiceIslandEntity {
    VoiceIslandEntity {
        kind: scd_voice_agent::VoiceEntityKind::Artist,
        name: name.into(),
        artist: String::new(),
        id: "1".into(),
    }
}

async fn wait(ms: u64) {
    for _ in 0..5 {
        tokio::task::yield_now().await;
    }
    tokio::time::advance(Duration::from_millis(ms)).await;
    for _ in 0..5 {
        tokio::task::yield_now().await;
    }
}

#[tokio::test(start_paused = true)]
async fn a_done_card_hides_after_the_undo_window() {
    let rig = rig();
    rig.island.set(done());
    let shown = rig.started.slice("test.island");
    assert_eq!(shown["hide_at"], json!(common::NOW + 6000));
    wait(5900).await;
    assert!(matches!(rig.island.view(), VoiceIslandView::Done { .. }));
    wait(200).await;
    assert_eq!(rig.island.view(), VoiceIslandView::Hidden);
    assert_eq!(rig.started.slice("test.island")["hide_at"], json!(null));
}

#[tokio::test(start_paused = true)]
async fn each_notice_has_its_own_time() {
    let rig = rig();
    let cases = [
        (VoiceIslandView::NotFound { heard: "x".into() }, 9000),
        (
            VoiceIslandView::Failed {
                display: "x".into(),
            },
            4500,
        ),
    ];
    for (view, ms) in cases {
        rig.island.set(view);
        wait(ms - 100).await;
        assert_ne!(rig.island.view(), VoiceIslandView::Hidden, "{ms}");
        wait(200).await;
        assert_eq!(rig.island.view(), VoiceIslandView::Hidden, "{ms}");
    }
}

#[tokio::test(start_paused = true)]
async fn a_hold_keeps_the_card_and_the_release_starts_the_wait_again() {
    let rig = rig();
    rig.island.set(done());
    rig.island.hold(true);
    assert_eq!(rig.started.slice("test.island")["held"], json!(true));
    assert_eq!(rig.started.slice("test.island")["hide_at"], json!(null));
    wait(60_000).await;
    assert!(matches!(rig.island.view(), VoiceIslandView::Done { .. }));
    rig.island.hold(false);
    wait(5900).await;
    assert!(matches!(rig.island.view(), VoiceIslandView::Done { .. }));
    wait(200).await;
    assert_eq!(rig.island.view(), VoiceIslandView::Hidden);
}

#[tokio::test(start_paused = true)]
async fn a_new_card_restarts_the_clock() {
    let rig = rig();
    rig.island.set(done());
    wait(5000).await;
    rig.island.set(done());
    wait(5000).await;
    assert!(matches!(rig.island.view(), VoiceIslandView::Done { .. }));
    wait(1100).await;
    assert_eq!(rig.island.view(), VoiceIslandView::Hidden);
}

#[tokio::test(start_paused = true)]
async fn an_unanswered_question_cancels_the_engine_after_fifteen_seconds() {
    let rig = rig();
    rig.island.set(VoiceIslandView::Asking {
        id: "a".into(),
        heard: "x".into(),
        first: entity("one"),
        second: Some(entity("two")),
    });
    wait(14_900).await;
    assert_eq!(rig.cancels.load(Ordering::SeqCst), 0);
    wait(200).await;
    assert_eq!(rig.cancels.load(Ordering::SeqCst), 1);
    assert_eq!(rig.island.view(), VoiceIslandView::Hidden);
}

#[tokio::test(start_paused = true)]
async fn speech_holds_the_card_until_it_ends() {
    let rig = rig();
    rig.island.set(done());
    rig.island.state(VoicePhase::Speaking, None, false, false);
    wait(60_000).await;
    assert!(matches!(rig.island.view(), VoiceIslandView::Done { .. }));
    rig.island.state(VoicePhase::Idle, None, false, false);
    assert!(matches!(rig.island.view(), VoiceIslandView::Done { .. }));
    wait(6100).await;
    assert_eq!(rig.island.view(), VoiceIslandView::Hidden);
}

#[tokio::test(start_paused = true)]
async fn the_engine_states_drive_the_card() {
    let rig = rig();
    let source = Some(VoiceSource::Hotkey);
    rig.island
        .state(VoicePhase::Listening, source, false, false);
    assert_eq!(rig.island.view(), VoiceIslandView::Listening { source });
    rig.island.state(VoicePhase::Thinking, source, false, false);
    assert_eq!(rig.island.view(), VoiceIslandView::Thinking);
    rig.island.state(VoicePhase::Idle, source, false, false);
    assert_eq!(rig.island.view(), VoiceIslandView::Hidden);
    rig.island.state(VoicePhase::Speaking, None, false, false);
    assert_eq!(rig.island.view(), VoiceIslandView::Speaking);
    rig.island.state(VoicePhase::Idle, None, false, false);
    assert_eq!(rig.island.view(), VoiceIslandView::Hidden);
    rig.island.state(VoicePhase::Speaking, None, false, true);
    assert_eq!(rig.island.view(), VoiceIslandView::Hidden);
    rig.island.set(VoiceIslandView::Failed {
        display: "x".into(),
    });
    rig.island.state(VoicePhase::Idle, None, false, false);
    assert!(matches!(rig.island.view(), VoiceIslandView::Failed { .. }));
    rig.island.set(VoiceIslandView::Thinking);
    rig.island.failed(VoiceErrorCode::AsrFailed);
    assert_eq!(
        rig.island.view(),
        VoiceIslandView::Error {
            code: VoiceErrorCode::AsrFailed
        }
    );
    assert!(rig.time.load(Ordering::SeqCst) > 0);
}

#[tokio::test(start_paused = true)]
async fn a_lost_voice_marks_the_chat_card_and_a_read_time_follows_its_length() {
    let rig = rig();
    rig.island.set(VoiceIslandView::Chat {
        id: "a".into(),
        heard: String::new(),
        phase: VoiceChatPhase::Done,
        undo: None,
        voice_lost: false,
        chars: 100,
    });
    assert_eq!(
        rig.started.slice("test.island")["hide_at"],
        json!(common::NOW + 9500)
    );
    rig.island.failed(VoiceErrorCode::TtsFailed);
    assert!(matches!(
        rig.island.view(),
        VoiceIslandView::Chat {
            voice_lost: true,
            ..
        }
    ));
}

#[test]
fn every_engine_error_code_roundtrips_through_enum() {
    let all = [
        ("mic_denied", VoiceErrorCode::MicDenied),
        ("mic_busy", VoiceErrorCode::MicBusy),
        ("mic_lost", VoiceErrorCode::MicLost),
        ("no_models", VoiceErrorCode::NoModels),
        ("model_corrupt", VoiceErrorCode::ModelCorrupt),
        ("not_star", VoiceErrorCode::NotStar),
        ("network", VoiceErrorCode::Network),
        ("asr_failed", VoiceErrorCode::AsrFailed),
        ("tts_failed", VoiceErrorCode::TtsFailed),
        ("engine_missing", VoiceErrorCode::EngineMissing),
    ];
    for (raw, expected) in all {
        assert_eq!(VoiceErrorCode::from_engine(raw), expected);
        assert_eq!(expected.as_str(), raw);
        assert_eq!(serde_json::to_value(expected).unwrap(), json!(raw));
    }
}

#[tokio::test(start_paused = true)]
async fn closing_cancels_a_live_turn_but_not_a_new_listen() {
    let rig = rig();
    rig.island.set(VoiceIslandView::Thinking);
    rig.island.close();
    assert_eq!(rig.cancels.load(Ordering::SeqCst), 1);
    assert_eq!(rig.island.view(), VoiceIslandView::Hidden);
    rig.island.set(done());
    rig.island.close();
    assert_eq!(rig.cancels.load(Ordering::SeqCst), 1);
    rig.island.state(VoicePhase::Listening, None, false, false);
    rig.island.set(VoiceIslandView::Thinking);
    rig.island.close();
    assert_eq!(rig.cancels.load(Ordering::SeqCst), 1);
}
