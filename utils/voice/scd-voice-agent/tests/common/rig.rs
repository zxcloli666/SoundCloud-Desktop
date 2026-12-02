use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use sc_api::Api;
use sc_api::testing::{endpoints, net};
use sc_audio::{Engine as Audio, EngineConfig};
use sc_settings::Language;
use scd_hotkeys::{
    HotKey, HotkeyBackend, HotkeysConfig, KeyEvent, KeyState, RegisterError, Registrar,
    parse_accelerator,
};
use scd_media_keys::HeadsetHook;
use scd_opener::{OpenAction, OpenerConfig, SystemOpener};
use scd_voice_agent::{Commands, Permission, VoiceHost, VoiceMic, VoiceSetup};
use serde::Serialize;
use serde_json::{Value, json};
use tokio::sync::mpsc;
use ts_rs::TS;
use voice_audio::source::{Msg, OpenFn, SourceCtx};
use voice_audio::{Capture, Device, DeviceList, RefTap, Transport};
use voice_engine::{Ask, Clip, Output, Said, Server, Sink, Stream, Voice};

use super::{Started, start_with};

pub const HOTKEY: &str = "Control+Alt+KeyV";

#[derive(Clone, Default)]
pub struct Calls(pub Arc<Mutex<Vec<String>>>);

impl Calls {
    pub fn list(&self) -> Vec<String> {
        self.0.lock().unwrap().clone()
    }

    fn push(&self, call: String) {
        self.0.lock().unwrap().push(call);
    }
}

pub struct FakeOutput {
    pub calls: Calls,
    pub hushed: Mutex<Arc<AtomicBool>>,
}

impl Output for FakeOutput {
    fn duck(&self, level: f32) {
        self.calls.push(format!("duck {level:.2}"));
    }

    fn reference(&self, on: bool) {
        self.calls.push(format!("reference {on}"));
    }

    fn device(&self) -> Option<String> {
        None
    }

    fn speak(&self, stream: Stream) -> Result<Receiver<()>, String> {
        let calls = self.calls.clone();
        let hushed = Arc::new(AtomicBool::new(false));
        let previous = std::mem::replace(&mut *self.hushed.lock().unwrap(), hushed.clone());
        previous.store(true, Ordering::Relaxed);
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            let mut stream = stream;
            let rate = stream.rate();
            let started = Instant::now();
            let mut count = 0;
            while !hushed.load(Ordering::Relaxed) {
                let due = (started.elapsed().as_secs_f64() * rate as f64) as usize;
                let wanted = due.saturating_sub(count);
                let played: Vec<f32> = stream.by_ref().take(wanted).collect();
                count += played.len();
                if played.len() < wanted {
                    break;
                }
                std::thread::sleep(Duration::from_millis(5));
            }
            calls.push(format!("speak {count} at {rate}"));
            let _ = tx.send(());
        });
        Ok(rx)
    }

    fn hush(&self) {
        self.calls.push("hush".into());
        self.hushed.lock().unwrap().store(true, Ordering::Relaxed);
    }
}

pub struct Tone(pub usize);

impl Voice for Tone {
    fn rate(&self) -> u32 {
        24_000
    }

    fn say(&mut self, _: &str, sink: &mut dyn Sink) -> Result<(), String> {
        for _ in 0..self.0 {
            if !sink.wanted() {
                return Ok(());
            }
            sink.audio(vec![0.25; 2400]);
            std::thread::sleep(Duration::from_millis(100));
        }
        Ok(())
    }
}

pub struct Served(pub Clip);

impl Server for Served {
    fn say(&self, _: &Ask, _: &dyn Fn() -> bool) -> Result<Said, String> {
        Ok(Said {
            clip: Clip {
                samples: self.0.samples.clone(),
                rate: self.0.rate,
            },
            revision: None,
        })
    }
}

pub fn silent() -> OpenFn {
    Arc::new(|ctx: SourceCtx| {
        let _ = ctx.ready.send(Ok(()));
        while !ctx.stop.load(Ordering::Relaxed) {
            let _ = ctx.out.send(Msg::Chunk {
                input: ctx.input,
                samples: vec![0.0; 160],
                rate: 16_000,
            });
            std::thread::sleep(Duration::from_millis(10));
        }
    })
}

pub fn feeding(samples: Vec<f32>, rate: u32) -> OpenFn {
    Arc::new(move |ctx: SourceCtx| {
        let _ = ctx.ready.send(Ok(()));
        let started = Instant::now();
        let per = rate as usize / 100;
        let mut all = samples.clone();
        all.extend(std::iter::repeat_n(0.0, rate as usize * 12));
        for (at, chunk) in all.chunks(per).enumerate() {
            if ctx.stop.load(Ordering::Relaxed) {
                return;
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
            std::thread::sleep(Duration::from_millis(5));
        }
    })
}

pub fn one_device() -> DeviceList {
    DeviceList {
        inputs: vec![Device {
            id: "mic".into(),
            name: "Built-in Microphone".into(),
            transport: Transport::Builtin,
            default: true,
            group: None,
        }],
        outputs: Vec::new(),
    }
}

pub struct FakePermission {
    pub mic: Mutex<VoiceMic>,
    pub asked: Mutex<u32>,
}

impl Permission for FakePermission {
    fn status(&self) -> VoiceMic {
        *self.mic.lock().unwrap()
    }

    fn request(&self, done: Box<dyn FnOnce(bool) + Send>) {
        *self.asked.lock().unwrap() += 1;
        *self.mic.lock().unwrap() = VoiceMic::Granted;
        done(true);
    }
}

#[derive(Clone, Default)]
struct Keys {
    taken: Arc<Mutex<Vec<u32>>>,
}

impl Registrar for Keys {
    fn backend(&self) -> HotkeyBackend {
        HotkeyBackend::Native
    }

    fn register(&self, hotkey: HotKey) -> Result<(), RegisterError> {
        let mut taken = self.taken.lock().unwrap();
        if taken.contains(&hotkey.id()) {
            return Err(RegisterError::Taken);
        }
        taken.push(hotkey.id());
        Ok(())
    }

    fn unregister(&self, hotkey: HotKey) -> Result<(), RegisterError> {
        self.taken.lock().unwrap().retain(|id| *id != hotkey.id());
        Ok(())
    }
}

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct FakeAuth {
    pub premium: bool,
}

pub struct Plan {
    pub open: OpenFn,
    pub api: String,
    pub storage: String,
    pub server: Option<Arc<dyn Server>>,
    pub voice: Option<Arc<Mutex<dyn Voice>>>,
    pub models: Option<PathBuf>,
    pub commands: Option<Commands>,
    pub premium: bool,
    pub mic: VoiceMic,
    pub manifest: Option<(voice_models::Manifest, voice_models::Options)>,
    pub listing: fn() -> DeviceList,
    pub taken: Option<&'static str>,
}

impl Default for Plan {
    fn default() -> Self {
        Self {
            open: silent(),
            api: "http://127.0.0.1:9".into(),
            storage: "http://127.0.0.1:9".into(),
            server: None,
            voice: None,
            models: None,
            commands: None,
            premium: true,
            mic: VoiceMic::Granted,
            manifest: None,
            listing: one_device,
            taken: None,
        }
    }
}

pub struct Rig {
    pub started: Started,
    pub calls: Calls,
    pub keys: mpsc::UnboundedSender<KeyEvent>,
    pub hook: Arc<Mutex<Option<Arc<dyn HeadsetHook>>>>,
    pub opens: Arc<Mutex<Vec<OpenAction>>>,
    pub permission: Arc<FakePermission>,
    pub auth: sc_app::Slice<FakeAuth>,
    pub dir: tempfile::TempDir,
}

impl Rig {
    pub async fn call(&self, method: &str, args: Value) -> Result<Value, sc_rpc::RpcError> {
        self.started.app.dispatch(method, args).await
    }

    pub fn slice(&self, key: &str) -> Value {
        self.started.slice(key)
    }

    pub fn link(&self) -> Arc<scd_voice_agent::Link> {
        self.started
            .app
            .state::<scd_voice_agent::Voice>()
            .0
            .clone()
            .unwrap()
            .link
            .clone()
    }

    pub fn say(&self, text: &str) {
        self.link().send(voice_engine::Command::Text {
            text: text.to_owned(),
            source: voice_engine::Source::Hud,
        });
    }

    pub fn press_key(&self, state: KeyState) {
        let id = parse_accelerator(HOTKEY).unwrap().id();
        self.keys.send(KeyEvent { id, state }).unwrap();
    }

    pub fn version(&self, key: &str) -> u64 {
        self.started.app.snapshot(&[key.to_owned()]).slices[0].version
    }
}

pub async fn eventually(what: &str, check: impl FnMut() -> bool) {
    eventually_for(what, 15, check).await;
}

pub async fn eventually_for(what: &str, seconds: u64, mut check: impl FnMut() -> bool) {
    let until = Instant::now() + Duration::from_secs(seconds);
    while !check() {
        assert!(Instant::now() < until, "never happened: {what}");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

pub fn rig(plan: Plan) -> Rig {
    let dir = tempfile::tempdir().unwrap();
    let calls = Calls::default();
    let hook = Arc::new(Mutex::new(None));
    let opens = Arc::new(Mutex::new(Vec::new()));
    let permission = Arc::new(FakePermission {
        mic: Mutex::new(plan.mic),
        asked: Mutex::new(0),
    });
    let (key_tx, key_rx) = mpsc::unbounded_channel();
    let keys = Keys::default();
    if let Some(accelerator) = plan.taken {
        keys.taken
            .lock()
            .unwrap()
            .push(parse_accelerator(accelerator).unwrap().id());
    }
    let mut slot = None;
    let started = start_with(dir.path(), Language::Ru, |builder| {
        let auth = builder.slice(
            "auth.session",
            FakeAuth {
                premium: plan.premium,
            },
        );
        slot = Some(auth);
        let recorded = opens.clone();
        let opener = SystemOpener::new(OpenerConfig::new(Vec::new()).with_runner(Arc::new(
            move |action| {
                recorded.lock().unwrap().push(action);
                Ok(())
            },
        )));
        scd_opener::register(builder, Arc::new(opener));
        let hotkeys = scd_hotkeys::register(
            builder,
            HotkeysConfig::custom(Box::new(keys), Some(key_rx)),
            |_| {},
        );
        let audio = Audio::start(EngineConfig {
            cache_dir: None,
            silent: true,
        });
        let net = net(dir.path());
        let api = Api::new(net.clone(), endpoints(&plan.api, &plan.api, &plan.storage));
        api.set_session(Some(sc_api::Session {
            token: "token".into(),
            premium: plan.premium,
        }));
        let output = calls.clone();
        let port = hook.clone();
        let mut setup = VoiceSetup::system();
        setup.capture = Some(Box::new(move |tap: RefTap| {
            Capture::with_source(tap, plan.open)
        }));
        setup.output = Some(Box::new(move |_| {
            Box::new(FakeOutput {
                calls: output,
                hushed: Mutex::default(),
            })
        }));
        setup.listing = plan.listing;
        setup.manifest = plan.manifest;
        setup.permission = Some(permission.clone());
        setup.voice = plan.voice;
        setup.server = plan.server;
        setup.commands = plan.commands;
        setup.models_root = plan.models.or_else(|| Some(dir.path().join("models")));
        Some(VoiceHost {
            api,
            net,
            audio,
            hotkeys,
            headset: Arc::new(move |next| *port.lock().unwrap() = next),
            storage: plan.storage,
            setup,
        })
    });
    Rig {
        started,
        calls,
        keys: key_tx,
        hook,
        opens,
        permission,
        auth: slot.unwrap(),
        dir,
    }
}

pub fn enabled() -> Value {
    json!({"enabled": true})
}
