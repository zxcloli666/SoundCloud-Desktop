use std::sync::Arc;

use sc_notify::Notifier;
use scd_notify::NotifyHandle;
use scd_tray::TrayHandle;

pub fn on_click(notify: &NotifyHandle, tray: TrayHandle) {
    notify.on_click(Arc::new(move |_| {
        tray.show_window();
    }));
}
