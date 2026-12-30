use std::num::NonZero;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::{Duration, Instant};

use super::*;
use crate::PreviewRequest;
use crate::decode::Input;
use crate::testing::wav;

const BOUND: Duration = Duration::from_secs(3);

fn join_within(label: &str, work: impl FnOnce() + Send + 'static) {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        work();
        let _ = tx.send(());
    });
    rx.recv_timeout(BOUND)
        .unwrap_or_else(|_| panic!("{label} hung past {}s", BOUND.as_secs()));
}

#[test]
fn preview_play_with_start_ms_does_not_hang_runtime_drop() {
    let audio = wav(5.0, 440.0, 0.3);
    for i in 0..40u64 {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let engine = Engine::start(EngineConfig {
            cache_dir: None,
            silent: true,
        });
        let bytes = audio.clone();
        let req = PreviewRequest {
            volume: 0.0,
            generation: 1,
            start_ms: 2_000,
            fade_in_ms: 200,
            crossfade_ms: 0,
            end_ms: Some(4_000),
            report: true,
        };
        let handle = rt.spawn(async move {
            let _ = engine.preview().play(Input::Bytes(bytes), req).await;
        });
        rt.block_on(async {
            tokio::time::sleep(Duration::from_micros((i % 25) * 100)).await;
        });
        drop(handle);
        join_within(&format!("runtime drop iter {i}"), move || drop(rt));
    }
}

#[tokio::test]
async fn seek_and_reload_finish_when_output_mixer_is_dead() {
    let engine = Engine::start(EngineConfig {
        cache_dir: None,
        silent: true,
    });
    engine.set_volume(0.0);
    let (dead_mixer, consumer) =
        rodio::mixer::mixer(NonZero::new(2).unwrap(), NonZero::new(44_100).unwrap());
    drop(consumer);
    *engine.core.mixer.lock().unwrap() = dead_mixer;
    engine
        .load(Input::Bytes(wav(10.0, 440.0, 0.3)), LoadOptions::default())
        .await
        .unwrap();

    let for_seek = engine.clone();
    join_within("seek on dead mixer", move || {
        for_seek.seek(4.5).unwrap();
    });
    assert!((engine.position() - 4.5).abs() < 0.1);

    let for_reload = engine.clone();
    join_within("reload_current_track on dead mixer", move || {
        for_reload.reload_current_track().unwrap();
    });
    assert!((engine.position() - 4.5).abs() < 0.1);
}

#[tokio::test]
async fn live_seek_preserves_declick_without_click_or_overlap() {
    let engine = Engine::start(EngineConfig {
        cache_dir: None,
        silent: true,
    });
    engine.set_volume(1.0);
    engine.set_normalization(false);
    let (mixer, mut out) =
        rodio::mixer::mixer(NonZero::new(2).unwrap(), NonZero::new(44_100).unwrap());
    *engine.core.mixer.lock().unwrap() = mixer;

    engine
        .load(Input::Bytes(wav(6.0, 440.0, 0.5)), LoadOptions::default())
        .await
        .unwrap();

    let mut prev_l = 0.0f32;
    for _ in 0..4410 {
        prev_l = out.next().unwrap_or(0.0);
        let _ = out.next();
    }

    let handle = engine.clone();
    let (done_tx, done_rx) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = done_tx.send(handle.seek(3.0));
    });

    let mut max_jump = 0.0f32;
    let mut peak = 0.0f32;
    let deadline = Instant::now() + BOUND;
    loop {
        let l = out.next().unwrap_or(0.0);
        let _ = out.next();
        max_jump = max_jump.max((l - prev_l).abs());
        peak = peak.max(l.abs());
        prev_l = l;
        match done_rx.recv_timeout(Duration::from_millis(1)) {
            Ok(result) => {
                result.unwrap();
                break;
            }
            Err(RecvTimeoutError::Timeout) => {
                assert!(Instant::now() < deadline, "live seek timed out");
            }
            Err(RecvTimeoutError::Disconnected) => panic!("seek thread ended without a reply"),
        }
    }
    for _ in 0..4410 {
        let l = out.next().unwrap_or(0.0);
        let _ = out.next();
        max_jump = max_jump.max((l - prev_l).abs());
        peak = peak.max(l.abs());
        prev_l = l;
    }
    assert!(
        peak < 0.65,
        "double-output overlap during seek: peak={peak}"
    );
    assert!(
        max_jump < 0.12,
        "audible click across seek: max_jump={max_jump}"
    );
}
