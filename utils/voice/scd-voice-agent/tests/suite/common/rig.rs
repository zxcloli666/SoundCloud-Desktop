use std::path::PathBuf;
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
use scd_voice_agent::{Commands, Permission, Port, Source, VoiceHost, VoiceMic, VoiceSetup};
use serde::Serialize;
use serde_json::{Value, json};
use tokio::sync::mpsc;
use ts_rs::TS;
use voice_audio::source::OpenFn;
use voice_audio::{Capture, DeviceList, RefTap};
use voice_engine::{Server, Voice};

use super::fakes::{Calls, FakeOutput, one_device, silent};
use super::{Started, start_with};

pub const HOTKEY: &str = "Control+Alt+KeyV";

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
#[serde(rename_all = "snake_case")]
pub struct FakeAuth {
    pub premium: bool,
    pub logged_in: bool,
}

pub struct Plan {
    pub open: OpenFn,
    pub api: String,
    pub storage: String,
    pub server: Option<Arc<dyn Server>>,
    pub voice: Option<Arc<Mutex<dyn Voice>>>,
    pub models: Option<PathBuf>,
    pub commands: Option<Commands>,
    pub bind: Option<(Arc<dyn Port>, Arc<dyn Source>)>,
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
            bind: None,
            premium: true,
            mic: VoiceMic::Granted,
            manifest: None,
            listing: one_device,
            taken: None,
        }
    }
}

struct OwnedRuntime(Option<tokio::runtime::Runtime>);

impl Drop for OwnedRuntime {
    fn drop(&mut self) {
        if let Some(runtime) = self.0.take() {
            let _ = std::thread::spawn(move || drop(runtime)).join();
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
    pub owned: sc_app::Slice<Value>,
    _runtime: OwnedRuntime,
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
    let runtime = (tokio::runtime::Handle::current().runtime_flavor()
        != tokio::runtime::RuntimeFlavor::CurrentThread)
        .then(|| {
            tokio::runtime::Builder::new_multi_thread()
                .worker_threads(2)
                .enable_all()
                .build()
                .unwrap()
        });
    let _entered = runtime.as_ref().map(|rt| rt.enter());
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
    let mut owned_slot = None;
    let started = start_with(dir.path(), Language::Ru, |builder| {
        let auth = builder.slice(
            "auth.session",
            FakeAuth {
                premium: plan.premium,
                logged_in: true,
            },
        );
        slot = Some(auth);
        owned_slot = Some(builder.slice("library.owned", json!({"epoch": 0})));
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
    if let Some((port, source)) = plan.bind {
        scd_voice_agent::bind_with(&started.app, port, source, Duration::from_millis(300));
    }
    drop(_entered);
    Rig {
        started,
        calls,
        keys: key_tx,
        hook,
        opens,
        permission,
        auth: slot.unwrap(),
        owned: owned_slot.unwrap(),
        _runtime: OwnedRuntime(runtime),
        dir,
    }
}

pub fn enabled() -> Value {
    json!({"enabled": true})
}
