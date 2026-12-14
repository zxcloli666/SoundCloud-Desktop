use std::path::Path;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use sc_api::Api;
use sc_api::testing::{endpoints, net};
use sc_app::{App, Config, NoPicker, Opener, PortError, Ports, Window};
use sc_settings::Language;
use sc_store::Store;
use scd_hotkeys::{HotKey, HotkeyBackend, HotkeysConfig, RegisterError, Registrar};
use scd_keychain::KeychainHandle;
use voice_audio::{Capture, DeviceList, RefTap};
use voice_engine::{Deps, Engine, Event, Output, Stream, Timing};
use voice_models::{FetchError, Response as FetchResponse, Store as ModelsStore};

use super::super::super::catalog::ApiCatalog;
use super::super::super::link::Link;
use super::super::super::setup::Permission;
use super::super::super::slices::Slices;
use super::super::super::wake_confirm::WakeConfirm;
use super::super::spawn;
use crate::handle::VoiceHandle;
use crate::island::Island;
use crate::live::VoiceMic;
use crate::{VoiceDeps, register};

struct Stub;

impl Window for Stub {
    fn minimize(&self) -> Result<(), PortError> {
        Ok(())
    }
    fn toggle_maximize(&self) -> Result<(), PortError> {
        Ok(())
    }
    fn close(&self) -> Result<(), PortError> {
        Ok(())
    }
    fn start_drag(&self) -> Result<(), PortError> {
        Ok(())
    }
    fn set_fullscreen(&self, _: bool) -> Result<(), PortError> {
        Ok(())
    }
    fn is_fullscreen(&self) -> Result<bool, PortError> {
        Ok(false)
    }
}

impl Opener for Stub {
    fn open_url(&self, _: &str) -> Result<(), PortError> {
        Ok(())
    }
    fn reveal_path(&self, _: &Path) -> Result<(), PortError> {
        Ok(())
    }
}

impl Registrar for Stub {
    fn backend(&self) -> HotkeyBackend {
        HotkeyBackend::Native
    }
    fn register(&self, _: HotKey) -> Result<(), RegisterError> {
        Ok(())
    }
    fn unregister(&self, _: HotKey) -> Result<(), RegisterError> {
        Ok(())
    }
}

impl Output for Stub {
    fn duck(&self, _: f32) {}
    fn reference(&self, _: bool) {}
    fn device(&self) -> Option<String> {
        None
    }
    fn speak(&self, _: Stream) -> Result<std::sync::mpsc::Receiver<()>, String> {
        let (tx, rx) = channel();
        let _ = tx.send(());
        Ok(rx)
    }
    fn hush(&self) {}
}

impl Permission for Stub {
    fn status(&self) -> VoiceMic {
        VoiceMic::Granted
    }
    fn request(&self, done: Box<dyn FnOnce(bool) + Send>) {
        done(true);
    }
}

impl voice_models::Fetch for Stub {
    fn get(&self, _: &str, _: u64) -> Result<FetchResponse, FetchError> {
        Err(FetchError::Network("unused".into()))
    }
}

pub(super) struct PumpRig {
    pub app: App,
    voice: VoiceHandle,
    pub link: Arc<Link>,
    tx: Option<Sender<Event>>,
    thread: Option<std::thread::JoinHandle<()>>,
    _dir: tempfile::TempDir,
}

impl PumpRig {
    pub fn slice(&self, key: &str) -> serde_json::Value {
        (*self.app.snapshot(&[key.to_owned()]).slices[0].value).clone()
    }

    pub fn send(&self, event: Event) {
        self.tx.as_ref().unwrap().send(event).unwrap();
    }
}

impl Drop for PumpRig {
    fn drop(&mut self) {
        self.tx.take();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
        self.link.wake_confirm.shutdown();
        self.link.island.shutdown();
        self.link.engine.quit(Duration::from_secs(2));
        self.voice.shutdown();
    }
}

pub(super) fn build_pump_rig(wake_timeout: Duration) -> PumpRig {
    let dir = tempfile::tempdir().unwrap();
    let rt = tokio::runtime::Handle::current();
    let store = Store::new(dir.path().join("state"), rt.clone());
    let config = Config {
        version: "0.1.0".into(),
        data_dir: dir.path().to_path_buf(),
        cache_dir: dir.path().join("cache"),
    };
    let ports = Ports {
        window: Arc::new(Stub),
        opener: Arc::new(Stub),
        picker: Arc::new(NoPicker),
    };
    let mut builder = App::builder(config, rt.clone(), ports);
    let settings = sc_settings::register(&mut builder, &store, None).unwrap();
    let _ = settings.update(|s| {
        s.language = Language::Ru;
        Ok(())
    });
    let chat_dir = dir.path().join("chat");
    let keychain = KeychainHandle::in_memory(&chat_dir, chat_dir.join("chat.db"));
    let desktop = scd_settings::register(&mut builder, &store, &keychain).unwrap();
    let hotkeys = scd_hotkeys::register(
        &mut builder,
        HotkeysConfig::custom(Box::new(Stub), None),
        |_| {},
    );
    let now = Arc::new(AtomicI64::new(1_764_100_000_000));
    let voice = register(
        &mut builder,
        VoiceDeps {
            store,
            settings,
            desktop,
            clock: Arc::new(move || now.load(Ordering::SeqCst)),
            host: None,
        },
    )
    .unwrap();
    let app = builder.build();
    let slices = app.state::<Slices>().clone();
    let api = Api::new(
        net(dir.path()),
        endpoints(
            "http://127.0.0.1:9",
            "http://127.0.0.1:9",
            "http://127.0.0.1:9",
        ),
    );
    let library = Arc::default();
    let catalog = ApiCatalog {
        api,
        rt: rt.clone(),
        library: Arc::clone(&library),
    };
    let models = Arc::new(ModelsStore::at(
        dir.path().join("models"),
        "http://127.0.0.1:9",
        Arc::new(Stub),
    ));
    let (engine, _unused) = Engine::start(Deps {
        capture: Capture::with_source(
            RefTap::new(),
            Arc::new(|ctx| {
                let _ = ctx.ready.send(Ok(()));
            }),
        ),
        store: models.clone(),
        catalog: Arc::new(catalog.clone()),
        output: Box::new(Stub),
        devices: DeviceList::default(),
        timing: Timing::default(),
        phrases: dir.path().join("phrases"),
        voice: None,
        server: None,
        stt: None,
    });
    let llm_http = crate::chat::DirectLlm::client();
    let direct = Arc::new(crate::chat::DirectLlm::new(
        llm_http.clone(),
        crate::chat::LlamaRunner::new(models.clone(), llm_http, &rt, Arc::new(|_| {})),
        Arc::new(crate::chat::MemoryApiKeyVault::default()),
    ));
    let island = Island::new(
        slices.island.clone(),
        rt.clone(),
        voice.clock.clone(),
        Arc::new(|| {}),
    );
    let link = Arc::new(Link {
        engine,
        store: models,
        slices,
        voice: voice.clone(),
        library,
        catalog,
        permission: Arc::new(Stub),
        hotkeys,
        listing: DeviceList::default,
        commands: None,
        island,
        exec: Mutex::default(),
        chat: Arc::default(),
        direct,
        app_store: app.store().clone(),
        applied: Mutex::default(),
        star: Arc::new(true.into()),
        meter: false.into(),
        drawing: Arc::new(true.into()),
        drawing_task: Mutex::default(),
        devices: Mutex::default(),
        watching: Mutex::default(),
        installs: Mutex::default(),
        previewing: Mutex::default(),
        wake_confirm: WakeConfirm::with_timeout(voice.clone(), rt, wake_timeout),
    });
    let (tx, rx) = channel();
    let thread = spawn(link.clone(), rx);
    PumpRig {
        app,
        voice,
        link,
        tx: Some(tx),
        thread,
        _dir: dir,
    }
}
