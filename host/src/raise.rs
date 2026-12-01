use std::sync::Arc;

use sc_notify::{Alert, ClickHandler, Notifier};
use scd_notify::NotifyHandle;
use scd_tray::TrayHandle;

pub struct RaiseOnClick {
    notify: NotifyHandle,
    tray: TrayHandle,
}

impl RaiseOnClick {
    pub fn new(notify: NotifyHandle, tray: TrayHandle) -> Self {
        Self { notify, tray }
    }
}

impl Notifier for RaiseOnClick {
    fn show(&self, alert: Alert) {
        self.notify.show(alert);
    }

    fn on_click(&self, handler: ClickHandler) {
        let tray = self.tray.clone();
        self.notify.on_click(Arc::new(move |id| {
            tray.show_window();
            handler(id);
        }));
    }

    fn clicked(&self, id: &str) {
        self.notify.clicked(id);
    }
}
