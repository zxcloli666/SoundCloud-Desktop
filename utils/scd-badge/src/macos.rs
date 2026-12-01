use std::ffi::c_int;

use objc2::MainThreadMarker;
use objc2_app_kit::NSApplication;
use objc2_foundation::NSString;
use sc_notify::BadgeState;

use crate::driver::BadgeDriver;
use crate::platform::MainThread;

unsafe extern "C" {
    fn pthread_main_np() -> c_int;
}

fn is_main_thread() -> bool {
    unsafe { pthread_main_np() != 0 }
}

struct MacDriver {
    dispatch: Option<MainThread>,
}

impl BadgeDriver for MacDriver {
    fn apply(&self, state: BadgeState) {
        let label = state.label();
        if is_main_thread() {
            set_dock_badge(label.as_deref());
            return;
        }
        let Some(dispatch) = &self.dispatch else {
            tracing::debug!("skipping macos dock badge update without main thread dispatcher");
            return;
        };
        dispatch(Box::new(move || set_dock_badge(label.as_deref())));
    }

    fn shutdown(&self) {
        self.apply(BadgeState::EMPTY);
    }
}

pub(crate) fn create(dispatch: Option<MainThread>) -> Box<dyn BadgeDriver> {
    Box::new(MacDriver { dispatch })
}

fn set_dock_badge(label: Option<&str>) {
    let Some(main_thread) = MainThreadMarker::new() else {
        return;
    };
    let text = label.map(NSString::from_str);
    NSApplication::sharedApplication(main_thread)
        .dockTile()
        .setBadgeLabel(text.as_deref());
}
