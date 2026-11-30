use std::ffi::c_int;
use std::sync::{Arc, Mutex, PoisonError, mpsc};

use global_hotkey::GlobalHotKeyManager;
use global_hotkey::hotkey::HotKey;

use crate::platform::MainThread;
use crate::registrar::{HotkeyBackend, RegisterError, Registrar, UnsupportedRegistrar, map_error};

unsafe extern "C" {
    fn pthread_main_np() -> c_int;
}

fn is_main_thread() -> bool {
    unsafe { pthread_main_np() != 0 }
}

struct MacRegistrar {
    dispatch: MainThread,
    manager: Arc<Mutex<Option<GlobalHotKeyManager>>>,
}

impl MacRegistrar {
    fn run_on_main<T: Send + 'static>(
        &self,
        job: impl FnOnce(&GlobalHotKeyManager) -> T + Send + 'static,
    ) -> Option<T> {
        let manager = Arc::clone(&self.manager);
        if is_main_thread() {
            let guard = manager.lock().unwrap_or_else(PoisonError::into_inner);
            return guard.as_ref().map(job);
        }
        let (tx, rx) = mpsc::channel();
        (self.dispatch)(Box::new(move || {
            let guard = manager.lock().unwrap_or_else(PoisonError::into_inner);
            let _ = tx.send(guard.as_ref().map(job));
        }));
        rx.recv().ok().flatten()
    }
}

impl Registrar for MacRegistrar {
    fn backend(&self) -> HotkeyBackend {
        HotkeyBackend::Native
    }

    fn register(&self, hotkey: HotKey) -> Result<(), RegisterError> {
        let Some(result) = self.run_on_main(move |manager| manager.register(hotkey)) else {
            return Err(RegisterError::Unsupported);
        };
        result.map_err(|error| {
            tracing::warn!(id = hotkey.id(), %error, "macos hotkey register failed");
            map_error(&error)
        })
    }

    fn unregister(&self, hotkey: HotKey) -> Result<(), RegisterError> {
        let Some(result) = self.run_on_main(move |manager| manager.unregister(hotkey)) else {
            return Ok(());
        };
        result.map_err(|error| {
            tracing::warn!(id = hotkey.id(), %error, "macos hotkey unregister failed");
            map_error(&error)
        })
    }
}

impl Drop for MacRegistrar {
    fn drop(&mut self) {
        let manager = Arc::clone(&self.manager);
        if is_main_thread() {
            let _ = manager
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .take();
            return;
        }
        (self.dispatch)(Box::new(move || {
            let _ = manager
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .take();
        }));
    }
}

pub(crate) fn create(dispatch: Option<MainThread>) -> Box<dyn Registrar> {
    let Some(dispatch) = dispatch else {
        tracing::info!("global hotkeys unavailable on macos without a main event loop");
        return Box::new(UnsupportedRegistrar(HotkeyBackend::Unavailable));
    };
    let created = if is_main_thread() {
        GlobalHotKeyManager::new()
    } else {
        let (tx, rx) = mpsc::channel();
        dispatch(Box::new(move || {
            let _ = tx.send(GlobalHotKeyManager::new());
        }));
        match rx.recv() {
            Ok(result) => result,
            Err(_) => {
                tracing::warn!("macos main thread dropped before hotkey manager started");
                return Box::new(UnsupportedRegistrar(HotkeyBackend::Unavailable));
            }
        }
    };
    match created {
        Ok(manager) => Box::new(MacRegistrar {
            dispatch,
            manager: Arc::new(Mutex::new(Some(manager))),
        }),
        Err(error) => {
            tracing::warn!(%error, "macos hotkey manager failed to start");
            Box::new(UnsupportedRegistrar(HotkeyBackend::Unavailable))
        }
    }
}
