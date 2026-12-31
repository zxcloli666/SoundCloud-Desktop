use std::num::NonZero;
use std::ops::Deref;
use std::sync::atomic::Ordering;
use std::sync::mpsc::RecvTimeoutError;
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

use rodio::mixer::MixerSource;
use tokio::sync::broadcast::Receiver;
use tokio::time::{sleep, timeout};

use super::*;
use crate::decode::Input;
use crate::error::Error;
use crate::testing::{silent_wav, wav};
use crate::{Crossfade, Curve, PreviewEvent, PreviewRequest};

const WAIT: Duration = Duration::from_secs(30);

static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

struct Rig {
    engine: Engine,
    _turn: MutexGuard<'static, ()>,
}

impl Deref for Rig {
    type Target = Engine;

    fn deref(&self) -> &Engine {
        &self.engine
    }
}

fn engine() -> Rig {
    let turn = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let engine = Engine::start(EngineConfig::default());
    engine.set_volume(0.0);
    Rig {
        engine,
        _turn: turn,
    }
}

fn bytes(seconds: f32) -> Input {
    Input::Bytes(wav(seconds, 440.0, 0.3))
}

async fn event(events: &mut Receiver<Event>, wanted: impl Fn(&Event) -> bool) -> Event {
    timeout(WAIT, async {
        loop {
            let event = events.recv().await.unwrap();
            if wanted(&event) {
                return event;
            }
        }
    })
    .await
    .expect("event did not arrive")
}

async fn until(check: impl Fn() -> bool) -> bool {
    timeout(WAIT, async {
        while !check() {
            sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .is_ok()
}

#[tokio::test]
async fn loading_reports_the_duration_and_starts_playing() {
    let engine = engine();
    let mut events = engine.subscribe();
    let loaded = engine
        .load(bytes(2.0), LoadOptions::default())
        .await
        .unwrap();
    assert!((loaded.duration.unwrap() - 2.0).abs() < 0.05);
    assert_eq!(engine.duration(), loaded.duration);
    assert_eq!(
        event(&mut events, |_| true).await,
        Event::Loaded {
            duration: loaded.duration
        }
    );
    assert_eq!(event(&mut events, |_| true).await, Event::Playing);
    assert!(until(|| engine.position() > 0.2).await);
    assert!(engine.is_playing());
}

#[tokio::test]
async fn a_paused_load_stays_at_zero_until_played() {
    let engine = engine();
    let options = LoadOptions {
        start_paused: true,
        ..LoadOptions::default()
    };
    engine.load(bytes(2.0), options).await.unwrap();
    sleep(Duration::from_millis(400)).await;
    assert!(engine.position() < 0.05);
    assert!(!engine.is_playing());

    engine.play();
    assert!(until(|| engine.position() > 0.2).await);
}

#[tokio::test]
async fn pause_freezes_the_position_and_play_resumes_it() {
    let engine = engine();
    let mut events = engine.subscribe();
    engine
        .load(bytes(5.0), LoadOptions::default())
        .await
        .unwrap();
    assert!(until(|| engine.position() > 0.2).await);

    engine.pause();
    event(&mut events, |event| *event == Event::Paused).await;
    sleep(Duration::from_millis(200)).await;
    let frozen = engine.position();
    sleep(Duration::from_millis(400)).await;
    assert!((engine.position() - frozen).abs() < 0.02);

    engine.play();
    event(&mut events, |event| *event == Event::Playing).await;
    assert!(until(|| engine.position() > frozen + 0.2).await);
}

#[tokio::test]
async fn seek_moves_the_position_and_reports_it() {
    let engine = engine();
    let mut events = engine.subscribe();
    engine
        .load(bytes(10.0), LoadOptions::default())
        .await
        .unwrap();
    engine.pause();

    engine.seek(6.5).unwrap();
    assert!((engine.position() - 6.5).abs() < 0.1);
    event(
        &mut events,
        |event| matches!(event, Event::Seeked { position } if *position == 6.5),
    )
    .await;
}

fn pull_frames(output: &mut MixerSource, frames: usize) {
    for _ in 0..frames * 2 {
        output.next();
    }
}

fn seek_pulling(engine: &Engine, output: &mut MixerSource, position: f64) {
    let handle = engine.clone();
    let (done_tx, done_rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        done_tx.send(handle.seek(position)).ok();
    });
    loop {
        pull_frames(output, 256);
        match done_rx.recv_timeout(Duration::from_millis(1)) {
            Ok(result) => {
                result.unwrap();
                return;
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => panic!("seek thread exited"),
        }
    }
}

fn frames_until_ended(engine: &Engine, output: &mut MixerSource, limit: usize) -> usize {
    let mut pulled = 0;
    while engine.is_playing() {
        assert!(pulled < limit, "track did not finish within {limit} frames");
        pull_frames(output, 441);
        pulled += 441;
    }
    pulled
}

#[tokio::test]
async fn the_rate_scales_the_clock_and_keeps_source_seconds() {
    let rate = 44_100u32;
    let engine = Engine::start(EngineConfig {
        silent: true,
        ..EngineConfig::default()
    });
    let (mixer, mut output) =
        rodio::mixer::mixer(NonZero::new(2).unwrap(), NonZero::new(rate).unwrap());
    *engine.core.mixer.lock().unwrap() = mixer;

    let paused = LoadOptions {
        start_paused: true,
        ..LoadOptions::default()
    };
    let warmup = rate as usize / 10;
    let window = rate as usize;
    let limit = rate as usize * 6;

    engine.load(bytes(8.0), paused.clone()).await.unwrap();
    pull_frames(&mut output, 512);
    seek_pulling(&engine, &mut output, 4.0);
    assert_eq!(engine.playback_rate(), 1.0);
    assert!((engine.position() - 4.0).abs() < 0.05);

    engine.play();
    pull_frames(&mut output, warmup);
    let from_1x = engine.position();
    pull_frames(&mut output, window);
    let moved_1x = engine.position() - from_1x;
    assert!(engine.is_playing());
    let tail_1x = frames_until_ended(&engine, &mut output, limit);
    let output_secs_1x = (warmup + window + tail_1x) as f64 / rate as f64;

    engine.load(bytes(8.0), paused).await.unwrap();
    pull_frames(&mut output, 512);
    seek_pulling(&engine, &mut output, 4.0);
    engine.set_rate(2.0);
    assert_eq!(engine.playback_rate(), 2.0);
    assert!((engine.position() - 4.0).abs() < 0.05);

    engine.play();
    pull_frames(&mut output, warmup);
    let from_2x = engine.position();
    pull_frames(&mut output, window);
    let moved_2x = engine.position() - from_2x;
    assert!(engine.is_playing());
    let tail_2x = frames_until_ended(&engine, &mut output, limit);
    let output_secs_2x = (warmup + window + tail_2x) as f64 / rate as f64;

    assert!((moved_1x - 1.0).abs() < 0.05, "{moved_1x}");
    assert!((moved_2x - 2.0).abs() < 0.05, "{moved_2x}");
    assert!(
        (moved_2x / moved_1x - 2.0).abs() < 0.05,
        "{moved_2x} / {moved_1x}"
    );
    assert!((output_secs_1x - 4.0).abs() < 0.1, "{output_secs_1x}");
    assert!((output_secs_2x - 2.0).abs() < 0.1, "{output_secs_2x}");
    assert!(
        (output_secs_1x / output_secs_2x - 2.0).abs() < 0.1,
        "{output_secs_1x} / {output_secs_2x}"
    );

    engine.pause();
    seek_pulling(&engine, &mut output, 4.0);
    assert!((engine.position() - 4.0).abs() < 0.05);
}

#[tokio::test]
async fn a_finished_track_reports_ended_once() {
    let engine = engine();
    let mut events = engine.subscribe();
    engine
        .load(bytes(0.8), LoadOptions::default())
        .await
        .unwrap();
    let ended = event(&mut events, |event| matches!(event, Event::Ended { .. })).await;
    assert_eq!(
        ended,
        Event::Ended {
            silence_skipped: false
        }
    );
    sleep(Duration::from_millis(500)).await;
    while let Ok(event) = events.try_recv() {
        assert!(!matches!(event, Event::Ended { .. }), "{event:?}");
    }
}

#[tokio::test]
async fn stop_drops_the_track() {
    let engine = engine();
    let mut events = engine.subscribe();
    engine
        .load(bytes(5.0), LoadOptions::default())
        .await
        .unwrap();
    engine.stop();
    event(&mut events, |event| *event == Event::Stopped).await;
    assert!(!engine.has_track());
    assert_eq!(engine.position(), 0.0);
    assert!(matches!(engine.seek(1.0), Err(Error::NoTrack)));
}

#[tokio::test]
async fn the_ab_loop_wraps_playback_back_to_a() {
    let engine = engine();
    let mut events = engine.subscribe();
    engine
        .load(bytes(20.0), LoadOptions::default())
        .await
        .unwrap();
    engine.set_ab_loop(Some(0.2), Some(0.8));
    event(
        &mut events,
        |event| matches!(event, Event::Seeked { position } if *position == 0.2),
    )
    .await;
    sleep(Duration::from_millis(600)).await;
    assert!(engine.position() < 1.0, "{}", engine.position());

    engine.set_ab_loop(Some(2.0), Some(1.0));
    assert!(until(|| engine.position() > 1.0).await);
}

#[tokio::test]
async fn the_newer_of_two_loads_wins() {
    let engine = engine();
    let first = engine.load(bytes(3.0), LoadOptions::default());
    let second = engine.load(bytes(7.0), LoadOptions::default());
    let (first, second) = tokio::join!(first, second);
    assert!(matches!(first, Err(Error::Superseded)));
    let duration = second.unwrap().duration.unwrap();
    assert!((duration - 7.0).abs() < 0.05);
    assert!((engine.duration().unwrap() - 7.0).abs() < 0.05);
}

#[tokio::test]
async fn a_load_cut_by_stop_does_not_come_back() {
    let engine = engine();
    let load = engine.load(bytes(3.0), LoadOptions::default());
    let stop = async {
        engine.stop();
    };
    let (loaded, ()) = tokio::join!(load, stop);
    assert!(matches!(loaded, Err(Error::Superseded)));
    assert!(!engine.has_track());
}

#[tokio::test]
async fn a_missing_file_and_garbage_are_errors() {
    let engine = engine();
    let missing = Input::Path("/definitely/not/here.mp3".into());
    assert!(matches!(
        engine.load(missing, LoadOptions::default()).await,
        Err(Error::Read { .. })
    ));
    let garbage = Input::Bytes(vec![7u8; 2048].into());
    assert!(matches!(
        engine.load(garbage, LoadOptions::default()).await,
        Err(Error::Decode(_))
    ));
}

#[tokio::test]
async fn a_file_path_loads_like_bytes() {
    let engine = engine();
    let path = std::env::temp_dir().join(format!("sc-audio-load-{}.wav", std::process::id()));
    std::fs::write(&path, wav(1.5, 330.0, 0.3)).unwrap();
    let loaded = engine
        .load(Input::Path(path.clone()), LoadOptions::default())
        .await
        .unwrap();
    assert!((loaded.duration.unwrap() - 1.5).abs() < 0.05);
    let _ = std::fs::remove_file(path);
}

#[tokio::test]
async fn crossfade_keeps_the_new_track_as_the_current_one() {
    let engine = engine();
    engine
        .load(bytes(10.0), LoadOptions::default())
        .await
        .unwrap();
    assert!(until(|| engine.position() > 0.3).await);
    let options = LoadOptions {
        crossfade: Some(Crossfade {
            ms: 400,
            curve: Curve::EqualPower,
        }),
        ..LoadOptions::default()
    };
    let loaded = engine.load(bytes(6.0), options).await.unwrap();
    assert!((loaded.duration.unwrap() - 6.0).abs() < 0.05);
    assert!(engine.position() < 0.5);
    sleep(Duration::from_millis(800)).await;
    assert!(engine.is_playing());
    assert!((engine.duration().unwrap() - 6.0).abs() < 0.05);
}

#[tokio::test]
async fn crossfade_isolates_outgoing_speed_pitch_and_eq_from_incoming_track() {
    let engine = engine();
    engine.set_rate(1.25);
    engine.set_pitch(1.1);
    engine.set_eq(true, &[4.0; 10], Some(-2.0));
    engine
        .load(bytes(10.0), LoadOptions::default())
        .await
        .unwrap();
    assert!(until(|| engine.position() > 0.2).await);

    let outgoing_sound = engine.core.sound.lock().unwrap().clone();
    let outgoing_speed = engine
        .core
        .player
        .lock()
        .unwrap()
        .as_ref()
        .unwrap()
        .speed_bits
        .clone();

    engine.prepare_crossfade();
    engine.set_rate(0.8);
    engine.set_pitch(0.9);
    engine.set_eq(false, &[0.0; 10], None);

    assert_eq!(f64::from_bits(outgoing_speed.load(Ordering::Relaxed)), 1.25);
    assert!((f32::from_bits(outgoing_sound.pitch.load(Ordering::Relaxed)) - 1.1).abs() < 1e-5);
    assert!(outgoing_sound.eq.read().unwrap().enabled);
    assert!((engine.playback_rate() - 0.8).abs() < 1e-6);
    assert!((engine.pitch_ratio() - 0.9).abs() < 1e-5);

    let options = LoadOptions {
        crossfade: Some(Crossfade {
            ms: 400,
            curve: Curve::EqualPower,
        }),
        ..LoadOptions::default()
    };
    engine.load(bytes(6.0), options).await.unwrap();

    let incoming_sound = engine.core.sound.lock().unwrap().clone();
    let incoming_speed = engine
        .core
        .player
        .lock()
        .unwrap()
        .as_ref()
        .unwrap()
        .speed_bits
        .clone();

    assert_eq!(f64::from_bits(outgoing_speed.load(Ordering::Relaxed)), 1.25);
    assert!((f32::from_bits(outgoing_sound.pitch.load(Ordering::Relaxed)) - 1.1).abs() < 1e-5);
    assert!(outgoing_sound.eq.read().unwrap().enabled);

    assert_eq!(f64::from_bits(incoming_speed.load(Ordering::Relaxed)), 0.8);
    assert!((f32::from_bits(incoming_sound.pitch.load(Ordering::Relaxed)) - 0.9).abs() < 1e-5);
    assert!(!incoming_sound.eq.read().unwrap().enabled);

    engine.set_rate(1.5);
    assert_eq!(f64::from_bits(outgoing_speed.load(Ordering::Relaxed)), 1.25);
    assert_eq!(f64::from_bits(incoming_speed.load(Ordering::Relaxed)), 1.5);
}

#[tokio::test]
async fn failed_crossfade_load_clears_staged_and_restores_current_track_controls() {
    let engine = engine();
    engine.set_rate(1.0);
    engine.set_pitch(1.0);
    engine
        .load(bytes(10.0), LoadOptions::default())
        .await
        .unwrap();
    assert!(until(|| engine.position() > 0.2).await);

    let current_sound = engine.core.sound.lock().unwrap().clone();
    let current_speed = engine
        .core
        .player
        .lock()
        .unwrap()
        .as_ref()
        .unwrap()
        .speed_bits
        .clone();

    engine.prepare_crossfade();
    engine.set_rate(1.3);
    engine.set_pitch(1.15);

    let options = LoadOptions {
        crossfade: Some(Crossfade {
            ms: 400,
            curve: Curve::EqualPower,
        }),
        ..LoadOptions::default()
    };
    let bad = Input::Bytes(vec![9u8; 2048].into());
    assert!(matches!(
        engine.load(bad, options).await,
        Err(Error::Decode(_))
    ));
    assert!(engine.core.staged_crossfade.lock().unwrap().is_none());

    engine.set_rate(0.75);
    engine.set_pitch(0.95);
    assert_eq!(f64::from_bits(current_speed.load(Ordering::Relaxed)), 0.75);
    assert!((f32::from_bits(current_sound.pitch.load(Ordering::Relaxed)) - 0.95).abs() < 1e-5);
}

#[tokio::test]
async fn leading_silence_is_skipped_when_asked() {
    let engine = engine();
    let mut events = engine.subscribe();
    engine.set_skip_silence(true);
    let intro = silent_wav(3.0);
    let music = wav(6.0, 440.0, 0.4);
    let joined = join_wav(&intro, &music);
    engine
        .load(Input::Bytes(joined), LoadOptions::default())
        .await
        .unwrap();
    let skipped = event(&mut events, |event| {
        matches!(event, Event::LeadSkipped { .. })
    })
    .await;
    let Event::LeadSkipped { target } = skipped else {
        unreachable!()
    };
    assert!((target - 2.95).abs() < 0.1, "{target}");
}

fn join_wav(first: &[u8], second: &[u8]) -> crate::decode::Bytes {
    let mut data = first[44..].to_vec();
    data.extend(&second[44..]);
    let mut bytes = first[..44].to_vec();
    bytes[4..8].copy_from_slice(&(36 + data.len() as u32).to_le_bytes());
    bytes[40..44].copy_from_slice(&(data.len() as u32).to_le_bytes());
    bytes.extend(data);
    bytes.into()
}

#[tokio::test]
async fn the_spectrum_runs_only_while_someone_listens() {
    let engine = engine();
    assert!(!engine.core.analyser.enabled.load(Ordering::Relaxed));
    engine
        .load(Input::Bytes(wav(10.0, 1000.0, 0.8)), LoadOptions::default())
        .await
        .unwrap();
    sleep(Duration::from_millis(300)).await;
    assert!(engine.core.analyser.samples_len() == 0);

    let mut frames = engine.subscribe_spectrum();
    let frame = timeout(WAIT, frames.recv()).await.unwrap().unwrap();
    assert_eq!(frame.len(), crate::NUM_BINS);
    assert!(frame.iter().any(|bin| *bin > 0.1));
    assert!(engine.core.analyser.enabled.load(Ordering::Relaxed));

    drop(frames);
    assert!(
        until(|| !engine.core.analyser.enabled.load(Ordering::Relaxed)).await,
        "the analyser kept running without listeners"
    );
}

#[tokio::test]
async fn dropping_the_engine_closes_the_streams() {
    let engine = engine();
    let mut events = engine.subscribe();
    let mut frames = engine.subscribe_spectrum();
    drop(engine);
    assert!(timeout(WAIT, events.recv()).await.unwrap().is_err());
    assert!(timeout(WAIT, frames.recv()).await.unwrap().is_err());
}

#[tokio::test]
async fn effects_and_eq_can_change_while_playing() {
    let engine = engine();
    engine
        .load(bytes(3.0), LoadOptions::default())
        .await
        .unwrap();
    engine.set_eq(true, &[3.0; 10], None);
    engine.set_pitch(1.2);
    engine.set_premium(true);
    engine.set_effects(crate::effects::Settings {
        reverb: 0.4,
        ..Default::default()
    });
    engine.set_normalization(false);
    assert!(until(|| engine.position() > 0.1).await);
}

#[tokio::test]
async fn switching_the_output_keeps_the_track_going() {
    let engine = engine();
    engine
        .load(bytes(10.0), LoadOptions::default())
        .await
        .unwrap();
    assert!(until(|| engine.position() > 0.5).await);
    let before = engine.position();
    let _ = engine.set_output_device(None).await;
    assert!(engine.position() >= before - 0.1);
    assert!(until(|| engine.position() > before + 0.5).await);
    engine.follow_default_output(true);
    assert!(engine.output_devices().await.is_ok());
}

#[tokio::test]
async fn the_preview_plays_on_its_own_and_reports_the_end() {
    let engine = engine();
    let preview = engine.preview();
    let mut events = preview.subscribe();
    let request = PreviewRequest {
        volume: 0.0,
        generation: 3,
        start_ms: 0,
        fade_in_ms: 0,
        crossfade_ms: 0,
        end_ms: Some(500),
        report: true,
    };
    let started = preview.play(bytes(5.0), request.clone()).await.unwrap();
    assert_eq!(started, 0);
    assert!(until(|| preview.position_ms().is_some()).await);
    assert_eq!(
        timeout(WAIT, events.recv()).await.unwrap().unwrap(),
        PreviewEvent::Ended { generation: 3 }
    );

    let stale = PreviewRequest {
        generation: 2,
        ..request.clone()
    };
    assert_eq!(preview.play(bytes(1.0), stale).await.unwrap(), 0);
    assert!(preview.position_ms().is_none());
}

#[tokio::test]
async fn a_preview_starts_where_it_is_told_and_stops_with_a_fade() {
    let engine = engine();
    let preview = engine.preview();
    let request = PreviewRequest {
        volume: 0.01,
        generation: 1,
        start_ms: 2000,
        fade_in_ms: 200,
        crossfade_ms: 0,
        end_ms: None,
        report: false,
    };
    assert_eq!(preview.play(bytes(5.0), request).await.unwrap(), 2000);
    assert!(preview.position_ms().unwrap() >= 2000);

    preview.stop(200, 1);
    assert!(until(|| preview.position_ms().is_none()).await);
}

#[tokio::test]
async fn the_handles_move_between_tasks() {
    fn shareable<T: Send + Sync + Clone + 'static>() {}
    shareable::<Engine>();
    shareable::<crate::Preview>();

    let engine = engine();
    let loaded = tokio::spawn({
        let engine = engine.clone();
        async move { engine.load(bytes(1.0), LoadOptions::default()).await }
    })
    .await
    .unwrap();
    assert!(loaded.is_ok());
}

#[tokio::test]
async fn a_fragmented_mp4_reports_its_duration() {
    let engine = engine();
    let bytes = include_bytes!("../decode/fixtures/fragmented.m4a");
    let loaded = engine
        .load(
            Input::Bytes(bytes.as_slice().into()),
            LoadOptions::default(),
        )
        .await
        .unwrap();
    assert!((loaded.duration.unwrap() - 3.0).abs() < 0.1);
}

#[tokio::test]
async fn a_silent_engine_keeps_the_wall_clock_and_opens_no_device() {
    let engine = Engine::start(EngineConfig {
        silent: true,
        ..EngineConfig::default()
    });
    let mut events = engine.subscribe();
    let started = Instant::now();
    engine
        .load(bytes(0.6), LoadOptions::default())
        .await
        .unwrap();
    event(&mut events, |event| matches!(event, Event::Ended { .. })).await;
    assert!(started.elapsed() >= Duration::from_millis(500));
    assert!(engine.set_output_device(None).await.is_err());
}
