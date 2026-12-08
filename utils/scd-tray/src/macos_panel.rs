use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Instant;

use objc2::rc::Retained;
use objc2::{MainThreadOnly, define_class};
use objc2_app_kit::{NSPanel, NSView, NSWindow};
use objc2_foundation::MainThreadMarker;

use crate::action::TrayAnchor;
use crate::macos::is_main_thread;
use crate::macos_panel_monitors::{PanelMonitors, install_monitors};
use crate::macos_panel_view::{apply_appearance, build_panel, position_panel};
use crate::menu_panel::VisibilityCallback;
use crate::menu_placement::{MenuGuard, clamp_menu_height};
use crate::platform::MainThread;

static NEXT_SLOT: AtomicU64 = AtomicU64::new(1);

define_class!(
    #[unsafe(super(NSPanel, NSWindow, objc2_app_kit::NSResponder, objc2::runtime::NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "ScdTrayMenuPanel"]
    pub(crate) struct TrayMenuPanel;

    impl TrayMenuPanel {
        #[unsafe(method(canBecomeKeyWindow))]
        fn can_become_key_window(&self) -> bool {
            true
        }

        #[unsafe(method(canBecomeMainWindow))]
        fn can_become_main_window(&self) -> bool {
            false
        }
    }
);

pub(crate) struct MacPanel {
    pub(crate) panel: Retained<TrayMenuPanel>,
    pub(crate) canvas: Retained<NSView>,
    pub(crate) guard: MenuGuard,
    pub(crate) height: f64,
    pub(crate) last_anchor: Option<TrayAnchor>,
    pub(crate) monitors: PanelMonitors,
    pub(crate) on_visibility: Option<VisibilityCallback>,
}

thread_local! {
    pub(crate) static PANELS: RefCell<HashMap<u64, MacPanel>> = RefCell::new(HashMap::new());
}

pub(crate) struct MacPanelHandle {
    slot: u64,
    dispatch: MainThread,
    closed: AtomicBool,
}

impl MacPanelHandle {
    pub(crate) fn attach(
        raw_ns_window: isize,
        dispatch: Option<MainThread>,
        dark: bool,
        on_visibility: Option<VisibilityCallback>,
    ) -> Option<Self> {
        let dispatch = dispatch?;
        if raw_ns_window == 0 {
            return None;
        }
        let slot = NEXT_SLOT.fetch_add(1, Ordering::Relaxed);
        let setup = move || {
            let Some(mtm) = MainThreadMarker::new() else {
                return;
            };
            if let Some(panel) = build_panel(raw_ns_window, dark, on_visibility, mtm) {
                PANELS.with(|map| {
                    map.borrow_mut().insert(slot, panel);
                });
            }
        };
        if is_main_thread() {
            setup();
        } else {
            dispatch(Box::new(setup));
        }
        Some(Self {
            slot,
            dispatch,
            closed: AtomicBool::new(false),
        })
    }

    pub(crate) fn toggle(&self, anchor: TrayAnchor) {
        let slot = self.slot;
        self.run_on_main(move || toggle_slot(slot, anchor));
    }

    pub(crate) fn hide(&self) {
        let slot = self.slot;
        self.run_on_main(move || hide_slot(slot));
    }

    pub(crate) fn set_height(&self, height: f64) {
        let slot = self.slot;
        let clamped = clamp_menu_height(height);
        self.run_on_main(move || resize_slot(slot, clamped));
    }

    pub(crate) fn set_dark(&self, dark: bool) {
        let slot = self.slot;
        self.run_on_main(move || {
            let panel = PANELS.with(|map| map.borrow().get(&slot).map(|e| e.panel.clone()));
            if let Some(panel) = panel {
                apply_appearance(&panel, dark);
            }
        });
    }

    pub(crate) fn shutdown(&self) {
        if self.closed.swap(true, Ordering::Relaxed) {
            return;
        }
        let slot = self.slot;
        let remove = move || {
            let removed = PANELS.with(|map| map.borrow_mut().remove(&slot));
            if let Some(mut entry) = removed {
                let was_visible = entry.guard.is_visible();
                entry.monitors.clear();
                entry.panel.orderOut(None);
                if was_visible && let Some(cb) = &entry.on_visibility {
                    cb(false);
                }
            }
        };
        if is_main_thread() {
            remove();
        } else {
            (self.dispatch)(Box::new(remove));
        }
    }

    fn run_on_main(&self, job: impl FnOnce() + Send + 'static) {
        if self.closed.load(Ordering::Relaxed) {
            return;
        }
        if is_main_thread() {
            job();
        } else {
            (self.dispatch)(Box::new(job));
        }
    }
}

impl Drop for MacPanelHandle {
    fn drop(&mut self) {
        self.shutdown();
    }
}

enum ToggleOp {
    None,
    Hide(
        Retained<TrayMenuPanel>,
        PanelMonitors,
        Option<VisibilityCallback>,
    ),
    Show(
        Retained<TrayMenuPanel>,
        Retained<NSView>,
        f64,
        Option<VisibilityCallback>,
    ),
}

fn toggle_slot(slot: u64, anchor: TrayAnchor) {
    let now = Instant::now();
    let op = PANELS.with(|map| {
        let mut borrow = map.borrow_mut();
        let Some(entry) = borrow.get_mut(&slot) else {
            return ToggleOp::None;
        };
        if entry.guard.is_visible() {
            let monitors = std::mem::replace(&mut entry.monitors, PanelMonitors::empty());
            entry.guard.mark_hidden(now);
            return ToggleOp::Hide(entry.panel.clone(), monitors, entry.on_visibility.clone());
        }
        if !entry.guard.can_open(now) {
            return ToggleOp::None;
        }
        entry.last_anchor = Some(anchor);
        entry.guard.mark_opened(now);
        ToggleOp::Show(
            entry.panel.clone(),
            entry.canvas.clone(),
            entry.height,
            entry.on_visibility.clone(),
        )
    });
    match op {
        ToggleOp::None => {}
        ToggleOp::Hide(panel, mut monitors, on_vis) => {
            monitors.clear();
            panel.orderOut(None);
            if let Some(cb) = on_vis {
                cb(false);
            }
        }
        ToggleOp::Show(panel, canvas, height, on_vis) => {
            position_panel(&panel, &anchor, height);
            panel.orderFrontRegardless();
            panel.makeKeyWindow();
            let _ = panel.makeFirstResponder(Some(&canvas));
            install_monitors(slot);
            if let Some(cb) = on_vis {
                cb(true);
            }
        }
    }
}

pub(crate) fn hide_slot(slot: u64) {
    let now = Instant::now();
    let op = PANELS.with(|map| {
        let mut borrow = map.borrow_mut();
        let entry = borrow.get_mut(&slot)?;
        if !entry.guard.is_visible() {
            return None;
        }
        let monitors = std::mem::replace(&mut entry.monitors, PanelMonitors::empty());
        entry.guard.mark_hidden(now);
        Some((entry.panel.clone(), monitors, entry.on_visibility.clone()))
    });
    if let Some((panel, mut monitors, on_vis)) = op {
        monitors.clear();
        panel.orderOut(None);
        if let Some(cb) = on_vis {
            cb(false);
        }
    }
}

fn resize_slot(slot: u64, height: f64) {
    let target = PANELS.with(|map| {
        let mut borrow = map.borrow_mut();
        let entry = borrow.get_mut(&slot)?;
        entry.height = height;
        entry
            .last_anchor
            .map(|anchor| (entry.panel.clone(), anchor))
    });
    if let Some((panel, anchor)) = target {
        position_panel(&panel, &anchor, height);
    }
}
