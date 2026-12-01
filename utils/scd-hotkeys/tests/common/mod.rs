#![allow(dead_code)]

use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex};

use global_hotkey::hotkey::HotKey;
use sc_app::{App, Config, NoPicker, Opener, PortError, Ports, Window};
use scd_hotkeys::{
    HotkeyAction, HotkeyBackend, HotkeysConfig, HotkeysHandle, KeyEvent, KeyState, RegisterError,
    Registrar, parse_accelerator,
};
use tempfile::TempDir;
use tokio::sync::mpsc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    Register(u32),
    Unregister(u32),
}

struct ScriptedInner {
    backend: HotkeyBackend,
    fail_on: HashMap<u32, RegisterError>,
    ops: Vec<Op>,
    registered: Vec<u32>,
}

#[derive(Clone)]
pub struct ScriptedRegistrar {
    inner: Arc<Mutex<ScriptedInner>>,
}

impl ScriptedRegistrar {
    pub fn native() -> Self {
        Self::with_backend(HotkeyBackend::Native)
    }

    pub fn with_backend(backend: HotkeyBackend) -> Self {
        Self {
            inner: Arc::new(Mutex::new(ScriptedInner {
                backend,
                fail_on: HashMap::new(),
                ops: Vec::new(),
                registered: Vec::new(),
            })),
        }
    }

    pub fn fail(&self, accelerator: &str, error: RegisterError) {
        let id = parse_accelerator(accelerator).unwrap().id();
        self.inner.lock().unwrap().fail_on.insert(id, error);
    }

    pub fn clear_fail(&self, accelerator: &str) {
        let id = parse_accelerator(accelerator).unwrap().id();
        self.inner.lock().unwrap().fail_on.remove(&id);
    }

    pub fn take_ops(&self) -> Vec<Op> {
        std::mem::take(&mut self.inner.lock().unwrap().ops)
    }

    pub fn registered_ids(&self) -> Vec<u32> {
        self.inner.lock().unwrap().registered.clone()
    }
}

impl Registrar for ScriptedRegistrar {
    fn backend(&self) -> HotkeyBackend {
        self.inner.lock().unwrap().backend
    }

    fn register(&self, hotkey: HotKey) -> Result<(), RegisterError> {
        let mut inner = self.inner.lock().unwrap();
        let id = hotkey.id();
        inner.ops.push(Op::Register(id));
        if inner.backend != HotkeyBackend::Native {
            return Err(RegisterError::Unsupported);
        }
        if let Some(error) = inner.fail_on.get(&id).copied() {
            return Err(error);
        }
        if inner.registered.contains(&id) {
            return Err(RegisterError::Taken);
        }
        inner.registered.push(id);
        Ok(())
    }

    fn unregister(&self, hotkey: HotKey) -> Result<(), RegisterError> {
        let mut inner = self.inner.lock().unwrap();
        let id = hotkey.id();
        inner.ops.push(Op::Unregister(id));
        inner.registered.retain(|&existing| existing != id);
        Ok(())
    }
}

pub struct Harness {
    pub _dir: TempDir,
    pub app: App,
    pub handle: HotkeysHandle,
    pub registrar: ScriptedRegistrar,
    pub events: mpsc::UnboundedSender<KeyEvent>,
    pub actions: mpsc::UnboundedReceiver<HotkeyAction>,
}

impl Harness {
    pub fn press(&self, accelerator: &str) {
        let id = parse_accelerator(accelerator).unwrap().id();
        self.events
            .send(KeyEvent {
                id,
                state: KeyState::Pressed,
            })
            .unwrap();
    }

    pub fn release(&self, accelerator: &str) {
        let id = parse_accelerator(accelerator).unwrap().id();
        self.events
            .send(KeyEvent {
                id,
                state: KeyState::Released,
            })
            .unwrap();
    }
}

struct NoopWindow;

impl Window for NoopWindow {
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

    fn set_fullscreen(&self, _fullscreen: bool) -> Result<(), PortError> {
        Ok(())
    }

    fn is_fullscreen(&self) -> Result<bool, PortError> {
        Ok(false)
    }
}

struct NoopOpener;

impl Opener for NoopOpener {
    fn open_url(&self, _url: &str) -> Result<(), PortError> {
        Ok(())
    }

    fn reveal_path(&self, _path: &Path) -> Result<(), PortError> {
        Ok(())
    }
}

pub fn test_harness(registrar: ScriptedRegistrar) -> Harness {
    let dir = tempfile::tempdir().unwrap();
    let runtime = tokio::runtime::Handle::current();
    let config = Config {
        version: "0.1.0".into(),
        data_dir: dir.path().to_path_buf(),
        cache_dir: dir.path().join("cache"),
    };
    let ports = Ports {
        window: Arc::new(NoopWindow),
        opener: Arc::new(NoopOpener),
        picker: Arc::new(NoPicker),
    };
    let (event_tx, event_rx) = mpsc::unbounded_channel();
    let (action_tx, action_rx) = mpsc::unbounded_channel();
    let mut builder = App::builder(config, runtime, ports);
    let hk_config = HotkeysConfig::custom(Box::new(registrar.clone()), Some(event_rx));
    let handle = scd_hotkeys::register(&mut builder, hk_config, move |action| {
        let _ = action_tx.send(action);
    });
    let app = builder.build();
    Harness {
        _dir: dir,
        app,
        handle,
        registrar,
        events: event_tx,
        actions: action_rx,
    }
}
