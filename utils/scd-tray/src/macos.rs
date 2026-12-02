use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::c_int;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc;

use objc2_foundation::MainThreadMarker;
use tray_icon::{TrayIcon, TrayIconBuilder};

use crate::action::TrayRect;
use crate::driver::{TrayBackend, TrayDriver, UnavailableDriver};
use crate::icon::TrayIconImage;
use crate::menu::MenuChange;
use crate::muda_menu::{to_tray_icon, to_tray_rect};
use crate::platform::{MainThread, TRAY_ID};

const AUTOSAVE_NAME: &str = "com.soundcloud.desktop.tray";

static NEXT_SLOT: AtomicU64 = AtomicU64::new(1);

unsafe extern "C" {
    fn pthread_main_np() -> c_int;
}

pub(crate) fn is_main_thread() -> bool {
    unsafe { pthread_main_np() != 0 }
}

struct NativeMacTray {
    tray: TrayIcon,
}

thread_local! {
    static SLOTS: RefCell<HashMap<u64, NativeMacTray>> = RefCell::new(HashMap::new());
}

struct MacDriver {
    slot: u64,
    dispatch: MainThread,
    closed: AtomicBool,
}

impl MacDriver {
    fn run_on_main(&self, job: impl FnOnce(&NativeMacTray) + Send + 'static) {
        let slot = self.slot;
        let run = move || {
            SLOTS.with(|slots| {
                if let Some(native) = slots.borrow().get(&slot) {
                    job(native);
                }
            });
        };
        if is_main_thread() {
            run();
        } else {
            (self.dispatch)(Box::new(run));
        }
    }

    fn query_on_main<T: Send + 'static>(
        &self,
        job: impl FnOnce(&NativeMacTray) -> T + Send + 'static,
    ) -> Option<T> {
        let slot = self.slot;
        if is_main_thread() {
            return SLOTS.with(|slots| slots.borrow().get(&slot).map(job));
        }
        let (tx, rx) = mpsc::channel();
        (self.dispatch)(Box::new(move || {
            let value = SLOTS.with(|slots| slots.borrow().get(&slot).map(job));
            let _ = tx.send(value);
        }));
        rx.recv().ok().flatten()
    }
}

impl TrayDriver for MacDriver {
    fn backend(&self) -> TrayBackend {
        TrayBackend::Native
    }

    fn available(&self) -> bool {
        !self.closed.load(Ordering::Relaxed)
    }

    fn apply_menu(&self, _changes: &[MenuChange]) {}

    fn set_icon(&self, icon: &TrayIconImage) {
        if self.closed.load(Ordering::Relaxed) {
            return;
        }
        let image = icon.clone();
        self.run_on_main(move |native| match to_tray_icon(&image) {
            Ok(icon) => {
                if let Err(error) = native.tray.set_icon(Some(icon)) {
                    tracing::warn!(%error, "macos tray set_icon failed");
                }
            }
            Err(error) => tracing::warn!(%error, "macos tray icon decode failed"),
        });
    }

    fn set_tooltip(&self, tooltip: &str) {
        if self.closed.load(Ordering::Relaxed) {
            return;
        }
        let text = tooltip.to_owned();
        self.run_on_main(move |native| {
            if let Err(error) = native.tray.set_tooltip(Some(text)) {
                tracing::warn!(%error, "macos tray set_tooltip failed");
            }
        });
    }

    fn set_bar_title(&self, title: Option<&str>) {
        if self.closed.load(Ordering::Relaxed) {
            return;
        }
        let text = title.map(str::to_owned);
        self.run_on_main(move |native| {
            native.tray.set_title(text.as_deref());
        });
    }

    fn clear_highlight(&self) {
        if self.closed.load(Ordering::Relaxed) {
            return;
        }
        self.run_on_main(|native| {
            if let Some(mtm) = MainThreadMarker::new()
                && let Some(item) = native.tray.ns_status_item()
                && let Some(button) = item.button(mtm)
            {
                button.highlight(false);
            }
        });
    }

    fn icon_rect(&self) -> Option<TrayRect> {
        if self.closed.load(Ordering::Relaxed) {
            return None;
        }
        self.query_on_main(|native| native.tray.rect().and_then(to_tray_rect))
            .flatten()
    }

    fn shutdown(&self) {
        if self.closed.swap(true, Ordering::Relaxed) {
            return;
        }
        let slot = self.slot;
        let remove = move || {
            SLOTS.with(|slots| {
                slots.borrow_mut().remove(&slot);
            });
        };
        if is_main_thread() {
            remove();
        } else {
            (self.dispatch)(Box::new(remove));
        }
    }
}

impl Drop for MacDriver {
    fn drop(&mut self) {
        self.shutdown();
    }
}

fn build_native(slot: u64, icon: TrayIconImage, tooltip: String) -> Result<(), String> {
    let tray_icon = to_tray_icon(&icon)?;
    let tray = TrayIconBuilder::new()
        .with_id(TRAY_ID)
        .with_tooltip(tooltip)
        .with_icon(tray_icon)
        .with_menu_on_left_click(false)
        .with_menu_on_right_click(false)
        .with_autosave_name(AUTOSAVE_NAME)
        .build()
        .map_err(|error| error.to_string())?;
    SLOTS.with(|slots| {
        slots.borrow_mut().insert(slot, NativeMacTray { tray });
    });
    Ok(())
}

pub(crate) fn create(
    dispatch: Option<MainThread>,
    icon: TrayIconImage,
    tooltip: String,
) -> Box<dyn TrayDriver> {
    let Some(dispatch) = dispatch else {
        tracing::info!("tray unavailable on macos without a main thread event loop");
        return Box::new(UnavailableDriver::new(
            "macos requires a main thread event loop",
        ));
    };
    let slot = NEXT_SLOT.fetch_add(1, Ordering::Relaxed);
    let created = if is_main_thread() {
        build_native(slot, icon, tooltip)
    } else {
        let (tx, rx) = mpsc::channel();
        dispatch(Box::new(move || {
            let _ = tx.send(build_native(slot, icon, tooltip));
        }));
        match rx.recv() {
            Ok(result) => result,
            Err(_) => {
                tracing::warn!("macos main thread dropped before tray started");
                return Box::new(UnavailableDriver::new("macos main thread stopped"));
            }
        }
    };
    match created {
        Ok(()) => Box::new(MacDriver {
            slot,
            dispatch,
            closed: AtomicBool::new(false),
        }),
        Err(error) => {
            tracing::warn!(%error, "macos tray icon failed to start");
            Box::new(UnavailableDriver::new(error))
        }
    }
}
