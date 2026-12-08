mod accelerator;
mod action;
mod code;
mod linux;
#[cfg(target_os = "macos")]
mod macos;
mod manager;
mod manager_actions;
mod manager_voice;
mod platform;
mod registrar;
mod rpc;
#[cfg(target_os = "windows")]
mod windows;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};

use sc_app::{Builder, Slice};
use tokio::sync::{broadcast, mpsc};
use tokio::task::AbortHandle;

use crate::manager::{ActionCallback, Manager};
use crate::platform::{EventPump, MainThread};

pub use global_hotkey::hotkey::HotKey;

pub use crate::accelerator::{
    Accelerator, ChordProblem, DomChord, build_accelerator, is_media_code, is_modifier_code,
    is_supported_code, parse_accelerator, validate_accelerator,
};
pub use crate::action::{GlobalHotkeys, HotkeyAction};
pub use crate::linux::runs_on_wayland;
pub use crate::manager::{HotkeysStatus, VoiceKeyEvent};
pub use crate::registrar::{
    HotkeyBackend, HotkeyStatus, KeyEvent, KeyState, RegisterError, Registrar, UnsupportedRegistrar,
};
pub use crate::rpc::{HotkeysSuspendArgs, HotkeysValidateArgs, HotkeysValidation};

pub const SLICE_KEY: &str = "hotkeys.status";

const VOICE_CAPACITY: usize = 32;

enum Backend {
    System {
        main_thread: Option<MainThread>,
    },
    Disabled,
    Custom {
        registrar: Box<dyn Registrar>,
        events: Option<mpsc::UnboundedReceiver<KeyEvent>>,
    },
}

pub struct HotkeysConfig {
    backend: Backend,
}

impl HotkeysConfig {
    pub fn system() -> Self {
        Self {
            backend: Backend::System { main_thread: None },
        }
    }

    pub fn disabled() -> Self {
        Self {
            backend: Backend::Disabled,
        }
    }

    pub fn custom(
        registrar: Box<dyn Registrar>,
        events: Option<mpsc::UnboundedReceiver<KeyEvent>>,
    ) -> Self {
        Self {
            backend: Backend::Custom { registrar, events },
        }
    }

    pub fn on_main_thread(
        &mut self,
        dispatch: impl Fn(Box<dyn FnOnce() + Send>) + Send + Sync + 'static,
    ) {
        if let Backend::System { main_thread } = &mut self.backend {
            *main_thread = Some(Arc::new(dispatch));
        }
    }
}

impl Default for HotkeysConfig {
    fn default() -> Self {
        Self::system()
    }
}

struct Running {
    _pump: Option<EventPump>,
    task: Option<AbortHandle>,
}

impl Drop for Running {
    fn drop(&mut self) {
        if let Some(task) = self.task.take() {
            task.abort();
        }
    }
}

#[derive(Clone)]
pub struct HotkeysHandle {
    manager: Arc<Manager>,
    slice: Slice<HotkeysStatus>,
    voice_tx: broadcast::Sender<VoiceKeyEvent>,
    running: Arc<Mutex<Option<Running>>>,
}

impl HotkeysHandle {
    pub fn apply(&self, enabled: bool, bindings: &GlobalHotkeys) {
        self.manager.apply(enabled, bindings);
    }

    pub fn set_forced_actions(&self, actions: &[HotkeyAction]) {
        self.manager.set_forced_actions(actions);
    }

    pub fn set_suspended(&self, suspended: bool) -> HotkeysStatus {
        self.manager.set_suspended(suspended)
    }

    pub fn set_voice_key(
        &self,
        accelerator: Option<&str>,
    ) -> Result<Option<HotkeyStatus>, ChordProblem> {
        self.manager.set_voice_key(accelerator)
    }

    pub fn voice_status(&self) -> Option<HotkeyStatus> {
        self.manager.voice_status()
    }

    pub fn voice_events(&self) -> broadcast::Receiver<VoiceKeyEvent> {
        self.voice_tx.subscribe()
    }

    pub fn status(&self) -> HotkeysStatus {
        self.manager.status()
    }

    pub fn duplicate_owner(
        &self,
        canonical: &str,
        exclude: Option<HotkeyAction>,
    ) -> Option<HotkeyAction> {
        self.manager.duplicate_owner(canonical, exclude)
    }

    pub fn slice(&self) -> &Slice<HotkeysStatus> {
        &self.slice
    }

    pub fn shutdown(&self) {
        let running = self
            .running
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        drop(running);
        self.manager.shutdown();
    }
}

pub fn register(
    app: &mut Builder,
    config: HotkeysConfig,
    on_action: impl Fn(HotkeyAction) + Send + Sync + 'static,
) -> HotkeysHandle {
    let (registrar, pump, events) = match config.backend {
        Backend::System { main_thread } => {
            let registrar = platform::create_registrar(main_thread);
            let (pump, events) = platform::start_pump(registrar.backend());
            (registrar, pump, events)
        }
        Backend::Disabled => (
            Box::new(UnsupportedRegistrar(HotkeyBackend::Unavailable)) as Box<dyn Registrar>,
            None,
            None,
        ),
        Backend::Custom { registrar, events } => (registrar, None, events),
    };

    let initial = HotkeysStatus {
        backend: registrar.backend(),
        suspended: false,
        is_default: true,
        statuses: BTreeMap::new(),
    };
    let slice = app.slice(SLICE_KEY, initial);
    let (voice_tx, _) = broadcast::channel(VOICE_CAPACITY);
    let callback: ActionCallback = Arc::new(on_action);
    let manager = Arc::new(Manager::new(
        registrar,
        slice.clone(),
        callback,
        voice_tx.clone(),
    ));

    let task = events.map(|mut rx| {
        let manager = Arc::clone(&manager);
        app.runtime()
            .spawn(async move {
                while let Some(event) = rx.recv().await {
                    manager.handle_event(event);
                }
            })
            .abort_handle()
    });

    let handle = HotkeysHandle {
        manager,
        slice,
        voice_tx,
        running: Arc::new(Mutex::new(Some(Running { _pump: pump, task }))),
    };
    app.provide(handle.clone());
    rpc::register_methods(app);
    handle
}
