use crate::common;

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use common::{no_models, rig_server_stt, silent, store};
use voice_engine::{
    ASR_RU, Command, Config, EXACT_RU, Event, Language, ListenAsk, ListenEvent, ListenServer,
    ListenStream, Mode, Source, State, VAD, hearing, llm_engine, required,
};
use voice_models::{Fetch, FetchError, Manifest, Options, Response, Store};

struct NoFetch;

impl Fetch for NoFetch {
    fn get(&self, _: &str, _: u64) -> Result<Response, FetchError> {
        Err(FetchError::Network("no network in tests".into()))
    }
}

type EmitFn = Box<dyn Fn(ListenEvent) + Send + Sync>;

#[derive(Default)]
struct FakeSttState {
    asks: Mutex<Vec<ListenAsk>>,
    chunks: AtomicUsize,
    ended: AtomicBool,
    cancelled: AtomicBool,
    emit: Mutex<Option<EmitFn>>,
    fail_on_open: Option<String>,
}

struct FakeStream(Arc<FakeSttState>);

impl ListenStream for FakeStream {
    fn push(&mut self, samples: &[f32], end: bool) -> Result<(), String> {
        if !samples.is_empty() {
            self.0.chunks.fetch_add(1, Ordering::Relaxed);
        }
        if end {
            self.0.ended.store(true, Ordering::Relaxed);
        }
        Ok(())
    }

    fn cancel(&mut self) {
        self.0.cancelled.store(true, Ordering::Relaxed);
    }
}

struct FakeListenServer(Arc<FakeSttState>);

impl ListenServer for FakeListenServer {
    fn open(
        &self,
        ask: ListenAsk,
        emit: Box<dyn Fn(ListenEvent) + Send + Sync>,
    ) -> Result<Box<dyn ListenStream>, String> {
        if let Some(err) = &self.0.fail_on_open {
            return Err(err.clone());
        }
        self.0.asks.lock().unwrap().push(ask);
        *self.0.emit.lock().unwrap() = Some(emit);
        Ok(Box::new(FakeStream(self.0.clone())))
    }
}

impl FakeSttState {
    fn send(&self, event: ListenEvent) {
        if let Some(emit) = self.emit.lock().unwrap().as_ref() {
            emit(event);
        }
    }
}

fn server_config() -> Config {
    let mut config = Config {
        enabled: true,
        mode: Mode::Server,
        language: Language::Ru,
        ..Config::default()
    };
    config.speak.replies = false;
    config
}

#[test]
fn server_and_hybrid_model_requirements() {
    let dir = no_models();
    let s = store(dir.path().to_path_buf());

    let mut server = Config {
        mode: Mode::Server,
        language: Language::Ru,
        ..Config::default()
    };
    server.speak.voice = "qwen-loli".into();
    assert!(hearing(&server).is_empty());
    assert!(required(&server, &s).is_empty());

    let mut hybrid = Config {
        mode: Mode::Hybrid,
        language: Language::Ru,
        ..Config::default()
    };
    hybrid.speak.voice = "qwen-loli".into();
    assert_eq!(hearing(&hybrid), vec![VAD, ASR_RU, EXACT_RU]);
    assert_eq!(
        required(&hybrid, &s),
        vec![VAD.to_string(), ASR_RU.to_string(), EXACT_RU.to_string()]
    );
}

#[test]
fn llm_engine_lookup_ignores_qwen_engine() {
    let dir = no_models();
    let s = store(dir.path().to_path_buf());
    assert_eq!(llm_engine(&s), None);

    let platform = voice_models::platform();
    let json = format!(
        r#"{{
            "models": [
                {{
                    "id": "qwen-engine-{platform}",
                    "version": "1",
                    "kind": "engine",
                    "language": "any",
                    "license": "MIT",
                    "unpacked_size": 1,
                    "platform": "{platform}",
                    "files": [{{"path": "scd-qwen", "size": 1, "sha256": "{}"}}]
                }},
                {{
                    "id": "llm-engine-{platform}",
                    "version": "1",
                    "kind": "engine",
                    "language": "any",
                    "license": "MIT",
                    "unpacked_size": 1,
                    "platform": "{platform}",
                    "files": [{{"path": "llama-server", "size": 1, "sha256": "{}"}}]
                }}
            ]
        }}"#,
        "0".repeat(64),
        "1".repeat(64)
    );
    let manifest = Manifest::parse(&json).unwrap().on(&platform);
    let manifest_dir = no_models();
    let store = Store::with_manifest(
        manifest_dir.path().to_path_buf(),
        manifest,
        Arc::new(NoFetch),
        Options::default(),
    );
    assert_eq!(
        llm_engine(&store),
        Some(format!("llm-engine-{platform}").as_str())
    );
}

#[test]
fn server_mode_streams_audio_and_handles_partial_speech_end_final() {
    let state = Arc::new(FakeSttState::default());
    let rig = rig_server_stt(
        silent(),
        Arc::new(FakeListenServer(state.clone())),
        server_config(),
    );

    rig.engine.send(Command::Start(Source::Button));
    rig.expect_state(State::Listening);

    let asks = state.asks.lock().unwrap();
    assert_eq!(asks.len(), 1);
    assert_eq!(asks[0].language, Language::Ru);
    assert_eq!(asks[0].sample_rate, 16_000);
    drop(asks);

    state.send(ListenEvent::Ready);
    state.send(ListenEvent::Partial("пау".into()));

    let mut saw_partial = false;
    for _ in 0..20 {
        if let Ok(Event::Partial(p)) = rig.events.recv_timeout(Duration::from_millis(200)) {
            assert_eq!(p.text, "пау");
            saw_partial = true;
            break;
        }
    }
    assert!(saw_partial);

    state.send(ListenEvent::SpeechEnd);
    std::thread::sleep(Duration::from_millis(40));
    assert!(state.ended.load(Ordering::Relaxed));

    state.send(ListenEvent::Final("пауза".into()));
    rig.expect_state(State::Thinking);
    let cmd = rig.command();
    assert_eq!(cmd.intent, "pause");
}

#[test]
fn server_mode_cancel_calls_stream_cancel_and_goes_idle() {
    let state = Arc::new(FakeSttState::default());
    let rig = rig_server_stt(
        silent(),
        Arc::new(FakeListenServer(state.clone())),
        server_config(),
    );

    rig.engine.send(Command::Start(Source::Button));
    rig.expect_state(State::Listening);

    rig.engine.send(Command::Cancel);
    rig.expect_state(State::Idle);
    assert!(state.cancelled.load(Ordering::Relaxed));
}

#[test]
fn server_mode_error_emits_error_and_returns_idle() {
    let state = Arc::new(FakeSttState::default());
    let rig = rig_server_stt(
        silent(),
        Arc::new(FakeListenServer(state.clone())),
        server_config(),
    );

    rig.engine.send(Command::Start(Source::Button));
    rig.expect_state(State::Listening);

    state.send(ListenEvent::Error("boom".into()));

    let mut saw_error = false;
    for _ in 0..20 {
        if let Ok(Event::Error(err)) = rig.events.recv_timeout(Duration::from_millis(200)) {
            assert_eq!(err.code, "server_stt_error");
            saw_error = true;
            break;
        }
    }
    assert!(saw_error);
    rig.expect_state(State::Idle);
}

#[test]
fn server_mode_disables_wake_watch() {
    let state = Arc::new(FakeSttState::default());
    let mut cfg = server_config();
    cfg.activation.wake.on = true;
    let rig = rig_server_stt(silent(), Arc::new(FakeListenServer(state.clone())), cfg);

    std::thread::sleep(Duration::from_millis(50));
    assert!(state.asks.lock().unwrap().is_empty());
    drop(rig);
}
