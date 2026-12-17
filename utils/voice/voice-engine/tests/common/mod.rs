#![allow(dead_code)]

mod models;
mod output;
mod server;
mod sources;

use std::path::PathBuf;
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use tempfile::TempDir;

use voice_audio::source::OpenFn;
use voice_audio::{Capture, RefTap};
use voice_engine::{
    Catalog, Chat, Command, Config, Deps, Engine, Event, ListenServer, Server, Source, Spoke,
    State, Timing, Voice,
};
use voice_models::Store;
use voice_resolve::FixtureCatalog;

#[allow(unused_imports)]
pub use self::{
    models::{models_ready, models_root, store},
    output::{Calls, FakeOutput, Heard},
    server::{Answer, FakeServer, Offline, REVISION, SERVED},
    sources::{Clips, devices, feeding, in_real_time, refusing, silent},
};

pub const CATALOG: &str = "kind\tname\tartist\tpopularity\taliases
artist\tСкриптонит\t\t6500000\tscriptonite
artist\tБаста\t\t3600000\tбасту
artist\tКино\t\t9000000\t
track\tХочу\tЗемфира\t3000000\t
track\tХочу\tМот\t900000\t
track\tЦепи\tСкриптонит\t3000000\t
";

pub struct Rig {
    pub engine: Engine,
    pub events: Receiver<Event>,
    pub calls: Calls,
    pub heard: Heard,
    pub phrases: PathBuf,
    pub spoke: Mutex<Vec<Spoke>>,
    _dirs: Vec<TempDir>,
}

pub fn timing() -> Timing {
    Timing {
        no_speech: Duration::from_millis(600),
        max_utterance: Duration::from_secs(12),
        ask: Duration::from_millis(400),
        done: Duration::from_millis(600),
        lookup: Duration::from_millis(300),
        chat: Duration::from_secs(20),
        synth: Duration::from_secs(5),
        server: Duration::from_secs(5),
        release: Duration::from_millis(80),
        opening: Duration::from_millis(150),
        pause: Duration::ZERO,
        unfinished_pause: Duration::ZERO,
    }
}

pub fn rig_with(open: OpenFn, catalog: Arc<dyn Catalog>, root: PathBuf, timing: Timing) -> Rig {
    rig_on(open, catalog, store(root), timing)
}

pub fn rig_on(open: OpenFn, catalog: Arc<dyn Catalog>, store: Arc<Store>, timing: Timing) -> Rig {
    let mut config = Config {
        enabled: true,
        ..Config::default()
    };
    config.speak.replies = false;
    rig_configured(open, catalog, store, timing, config)
}

pub fn rig_configured(
    open: OpenFn,
    catalog: Arc<dyn Catalog>,
    store: Arc<Store>,
    timing: Timing,
    config: Config,
) -> Rig {
    let rig = rig_of(open, catalog, store, timing, None, None);
    rig.engine.send(Command::Apply(Box::new(config)));
    rig
}

pub fn rig_speaking(voice: impl Voice + 'static, timing: Timing) -> Rig {
    let catalog = Arc::new(FixtureCatalog::from_tsv(CATALOG, true));
    rig_speaking_on(voice, catalog, timing)
}

pub fn rig_empty(open: OpenFn, catalog: Arc<dyn Catalog>, timing: Timing) -> Rig {
    let dir = no_models();
    rig_with(open, catalog, dir.path().to_path_buf(), timing).keep_dir(dir)
}

pub fn rig_speaking_on(
    voice: impl Voice + 'static,
    catalog: Arc<dyn Catalog>,
    timing: Timing,
) -> Rig {
    let dir = no_models();
    let rig = rig_of(
        silent(),
        catalog,
        store(dir.path().to_path_buf()),
        timing,
        Some(Arc::new(Mutex::new(voice))),
        None,
    )
    .keep_dir(dir);
    let config = Config {
        enabled: true,
        ..Config::default()
    };
    rig.engine.send(Command::Apply(Box::new(config)));
    rig
}

pub fn rig_served(
    server: Arc<dyn Server>,
    local: Option<Arc<Mutex<dyn Voice>>>,
    voice: &str,
    timing: Timing,
) -> Rig {
    let catalog = Arc::new(FixtureCatalog::from_tsv(CATALOG, true));
    let dir = no_models();
    let store = store(dir.path().to_path_buf());
    let rig = rig_of(silent(), catalog, store, timing, local, Some(server)).keep_dir(dir);
    let mut config = Config {
        enabled: true,
        ..Config::default()
    };
    config.speak.voice = voice.into();
    config.speak.server = true;
    rig.engine.send(Command::Apply(Box::new(config)));
    rig
}

pub fn no_models() -> TempDir {
    tempfile::tempdir().unwrap()
}

pub fn rig_server_stt(open: OpenFn, stt: Arc<dyn ListenServer>, config: Config) -> Rig {
    let catalog = Arc::new(FixtureCatalog::from_tsv(CATALOG, true));
    let dir = no_models();
    let store = store(dir.path().to_path_buf());
    let rig = rig_of_all(open, catalog, store, timing(), None, None, Some(stt)).keep_dir(dir);
    rig.engine.send(Command::Apply(Box::new(config)));
    rig
}

fn rig_of(
    open: OpenFn,
    catalog: Arc<dyn Catalog>,
    store: Arc<Store>,
    timing: Timing,
    voice: Option<Arc<Mutex<dyn Voice>>>,
    server: Option<Arc<dyn Server>>,
) -> Rig {
    rig_of_all(open, catalog, store, timing, voice, server, None)
}

fn rig_of_all(
    open: OpenFn,
    catalog: Arc<dyn Catalog>,
    store: Arc<Store>,
    timing: Timing,
    voice: Option<Arc<Mutex<dyn Voice>>>,
    server: Option<Arc<dyn Server>>,
    stt: Option<Arc<dyn ListenServer>>,
) -> Rig {
    let calls = Calls::default();
    let heard = Heard::default();
    let phrases_dir = tempfile::tempdir().unwrap();
    let phrases = phrases_dir.path().to_path_buf();
    let deps = Deps {
        capture: Capture::with_source(RefTap::new(), open),
        store,
        catalog,
        output: Box::new(FakeOutput {
            calls: calls.clone(),
            heard: heard.clone(),
            hushed: Mutex::default(),
        }),
        devices: devices(),
        timing,
        phrases: phrases.clone(),
        voice,
        server,
        stt,
    };
    let (engine, events) = Engine::start(deps);
    engine.send(Command::Star(true));
    Rig {
        engine,
        events,
        calls,
        heard,
        phrases,
        spoke: Mutex::default(),
        _dirs: vec![phrases_dir],
    }
}

pub fn rig() -> Rig {
    rig_empty(
        silent(),
        Arc::new(FixtureCatalog::from_tsv(CATALOG, true)),
        timing(),
    )
}

impl Rig {
    pub fn keep_dir(mut self, dir: TempDir) -> Self {
        self._dirs.push(dir);
        self
    }
    pub fn next(&self) -> Event {
        self.quiet_for(Duration::from_secs(20))
            .expect("no event in 20 s")
    }

    pub fn quiet_for(&self, time: Duration) -> Option<Event> {
        let until = Instant::now() + time;
        loop {
            let left = until.saturating_duration_since(Instant::now());
            match self.events.recv_timeout(left) {
                Ok(Event::Level(_) | Event::Partial(_) | Event::Timed(_) | Event::Heard(_)) => {
                    continue;
                }
                Ok(Event::Spoke(spoke)) => self.spoke.lock().unwrap().push(spoke),
                Ok(event) => return Some(event),
                Err(_) => return None,
            }
        }
    }

    pub fn state_event(&self) -> voice_engine::StateEvent {
        match self.next() {
            Event::State(s) => s,
            other => panic!("expected a state, got {other:?}"),
        }
    }

    pub fn finish(&self, id: &str, outcome: voice_engine::Outcome) {
        self.engine.send(Command::Done {
            id: id.into(),
            outcome,
        });
    }

    pub fn state(&self) -> (State, Source) {
        match self.next() {
            Event::State(s) => (s.state, s.source),
            other => panic!("expected a state, got {other:?}"),
        }
    }

    pub fn expect_state(&self, state: State) {
        assert_eq!(self.state().0, state);
    }

    pub fn command(&self) -> voice_engine::CommandEvent {
        match self.next() {
            Event::Command(c) => *c,
            other => panic!("expected a command, got {other:?}"),
        }
    }

    pub fn error(&self) -> &'static str {
        match self.next() {
            Event::Error(e) => e.code,
            other => panic!("expected an error, got {other:?}"),
        }
    }

    pub fn cancelled(&self) -> String {
        match self.next() {
            Event::Cancelled(turn) => turn.id,
            other => panic!("expected a cancelled turn, got {other:?}"),
        }
    }

    pub fn chat(&self, id: &str, step: Chat) {
        self.engine.send(Command::Chat {
            id: id.into(),
            step,
        });
    }

    pub fn text(&self, text: &str) {
        self.engine.send(Command::Text {
            text: text.into(),
            source: Source::Typed,
        });
    }

    pub fn done(&self, id: &str, speech: &str) {
        self.engine.send(Command::Done {
            id: id.into(),
            outcome: voice_engine::Outcome {
                ok: true,
                speech: speech.into(),
                display: speech.into(),
                ..voice_engine::Outcome::default()
            },
        });
    }
}

impl Drop for Rig {
    fn drop(&mut self) {
        self.engine.quit(Duration::from_secs(5));
    }
}
