use crate::common;

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use common::http::{Response, serve};
use common::rig::{HOTKEY, Plan, Rig, eventually_for, rig};
use serde_json::{Value, json};
use tokio::sync::Notify;
use voice_audio::source::{Msg, OpenFn, SourceCtx};
use voice_engine::{Command, CommandEvent, Outcome, Source};
use voice_models::{Fetch, FetchError, Response as FetchResponse, Status, Store};

struct NoFetch;

impl Fetch for NoFetch {
    fn get(&self, _: &str, _: u64) -> Result<FetchResponse, FetchError> {
        Err(FetchError::Network("no network in tests".into()))
    }
}

fn models_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.cache/store")
}

fn models_ready() -> bool {
    let store = Store::new(models_root(), Arc::new(NoFetch));
    let ok = [voice_engine::VAD, voice_engine::ASR_RU]
        .iter()
        .all(|id| matches!(store.status(id), Ok(Status::Ready)));
    if !ok {
        if std::env::var_os("CI").is_some_and(|v| !v.is_empty()) {
            panic!("models are not in {}", models_root().display());
        }
        eprintln!("models are not in {}, skipped", models_root().display());
    }
    ok
}

fn tracked_source(
    samples: Vec<f32>,
    rate: u32,
    running: Arc<AtomicBool>,
    stopped: Arc<Notify>,
) -> OpenFn {
    Arc::new(move |ctx: SourceCtx| {
        running.store(true, Ordering::SeqCst);
        let _ = ctx.ready.send(Ok(()));
        let per = (rate as usize / 100).max(1);
        let started = Instant::now();
        for (at, chunk) in samples.chunks(per).enumerate() {
            if ctx.stop.load(Ordering::Relaxed) {
                break;
            }
            let due = started + Duration::from_millis(10) * at as u32;
            std::thread::sleep(due.saturating_duration_since(Instant::now()));
            let _ = ctx.out.send(Msg::Chunk {
                input: ctx.input,
                samples: chunk.to_vec(),
                rate,
            });
        }
        while !ctx.stop.load(Ordering::Relaxed) {
            let _ = ctx.out.send(Msg::Chunk {
                input: ctx.input,
                samples: vec![0.0; per],
                rate,
            });
            std::thread::sleep(Duration::from_millis(10));
        }
        running.store(false, Ordering::SeqCst);
        stopped.notify_waiters();
    })
}

fn preview_wav_samples() -> (Vec<f32>, u32) {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/preview-loli.wav");
    let mut reader = hound::WavReader::open(&path).unwrap();
    let rate = reader.spec().sample_rate;
    let lead = rate as usize / 3;
    let mut samples = vec![0.0; lead];
    samples.extend(
        reader
            .samples::<i16>()
            .map(|sample| sample.unwrap() as f32 / 32_768.0),
    );
    (samples, rate)
}

async fn enable_with_models(rig: &Rig) {
    rig.call(
        "voice.patch",
        json!({
            "enabled": true,
            "language": "ru",
            "speak": { "replies": false },
            "activation": { "hotkey": HOTKEY, "hold": true }
        }),
    )
    .await
    .unwrap();
    eventually_for("models and devices ready", 30, || {
        let needed = rig.slice("voice.access")["needed"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        let vad_and_asr_ready = !needed
            .iter()
            .any(|id| id == voice_engine::VAD || id == voice_engine::ASR_RU);
        vad_and_asr_ready
            && !rig.slice("voice.devices")["inputs"]
                .as_array()
                .unwrap()
                .is_empty()
    })
    .await;
}

async fn wait_stopped(running: &AtomicBool, stopped: &Notify, what: &str) {
    let wait = stopped.notified();
    tokio::pin!(wait);
    wait.as_mut().enable();
    if running.load(Ordering::SeqCst) {
        tokio::time::timeout(Duration::from_secs(10), wait)
            .await
            .expect(what);
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn voice_start_enters_listening_and_voice_stop_returns_to_idle_on_silence() {
    if !models_ready() {
        return;
    }
    let running = Arc::new(AtomicBool::new(false));
    let stopped = Arc::new(Notify::new());
    let rig = rig(Plan {
        open: tracked_source(Vec::new(), 16_000, running.clone(), stopped.clone()),
        models: Some(models_root()),
        ..Plan::default()
    });
    enable_with_models(&rig).await;

    rig.call("voice.start", json!({ "source": "button" }))
        .await
        .unwrap();

    eventually_for("listening phase", 20, || {
        rig.slice("voice.state")["phase"] == "listening"
    })
    .await;
    let state = rig.slice("voice.state");
    assert_eq!(state["source"], "button");
    assert_eq!(state["input"], "mic");
    assert_eq!(state["error"], Value::Null);
    assert_eq!(rig.slice("voice.island")["view"]["kind"], "listening");
    assert!(running.load(Ordering::SeqCst));
    assert!(rig.calls.list().contains(&"duck 0.30".to_owned()));

    rig.call("voice.stop", json!(null)).await.unwrap();

    wait_stopped(&running, &stopped, "capture did not stop on voice.stop").await;
    eventually_for("idle after voice.stop", 20, || {
        rig.slice("voice.state")["phase"] == "idle"
    })
    .await;
    assert_eq!(rig.slice("voice.state")["error"], Value::Null);
    assert_eq!(rig.slice("voice.heard")["final"], "");
    eventually_for("ducking released", 10, || {
        rig.calls
            .list()
            .iter()
            .rev()
            .find(|call| call.starts_with("duck"))
            == Some(&"duck 1.00".to_owned())
    })
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn voice_stop_finalizes_captured_speech_and_delivers_heard_text_to_agent() {
    if !models_ready() {
        return;
    }
    let running = Arc::new(AtomicBool::new(false));
    let stopped = Arc::new(Notify::new());
    let (samples, rate) = preview_wav_samples();
    let received: Arc<Mutex<Vec<CommandEvent>>> = Arc::default();
    let seen = received.clone();
    let api = serve(|_| Response::json(200, r#"{"results":{}}"#)).await;
    let rig = rig(Plan {
        api: api.base.clone(),
        open: tracked_source(samples, rate, running.clone(), stopped.clone()),
        models: Some(models_root()),
        commands: Some(Arc::new(move |link, command| {
            let id = command.id.clone();
            seen.lock().unwrap().push(command);
            link.send(Command::Done {
                id,
                outcome: Outcome {
                    ok: true,
                    ..Outcome::default()
                },
            });
        })),
        ..Plan::default()
    });
    enable_with_models(&rig).await;

    rig.call("voice.start", json!({ "source": "hotkey" }))
        .await
        .unwrap();
    eventually_for("listening on hotkey", 20, || {
        rig.slice("voice.state")["phase"] == "listening"
    })
    .await;
    eventually_for("speech partial recognised while listening", 20, || {
        !rig.slice("voice.heard")["partial"]
            .as_str()
            .unwrap_or_default()
            .trim()
            .is_empty()
    })
    .await;
    assert_eq!(rig.slice("voice.state")["phase"], "listening");

    rig.call("voice.stop", json!(null)).await.unwrap();

    wait_stopped(&running, &stopped, "capture did not stop on voice.stop").await;
    eventually_for("finalised heard text reached agent command", 20, || {
        !received.lock().unwrap().is_empty()
            && !rig.slice("voice.heard")["final"]
                .as_str()
                .unwrap_or_default()
                .trim()
                .is_empty()
    })
    .await;
    let commands = received.lock().unwrap().clone();
    assert_eq!(commands.len(), 1);
    assert_eq!(commands[0].source, Source::Hotkey);
    let final_text = rig.slice("voice.heard")["final"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(!final_text.trim().is_empty());
    assert_eq!(commands[0].heard, final_text);

    eventually_for("idle after finalised command", 20, || {
        rig.slice("voice.state")["phase"] == "idle"
    })
    .await;
    eventually_for("ducking released", 10, || {
        rig.calls
            .list()
            .iter()
            .rev()
            .find(|call| call.starts_with("duck"))
            == Some(&"duck 1.00".to_owned())
    })
    .await;
}
