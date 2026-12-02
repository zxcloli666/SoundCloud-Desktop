use std::sync::Arc;

use sc_app::Builder;
use scd_boot::{BootHandle, BootState};
use scd_settings::DesktopSettingsHandle;
use tokio::task::AbortHandle;

pub struct Registered {
    pub boot: BootHandle,
    pub fd_monitor: Option<AbortHandle>,
}

pub fn register(app: &mut Builder, state: BootState, desktop: DesktopSettingsHandle) -> Registered {
    let on_software = desktop.clone();
    let boot = scd_boot::register(
        app,
        state,
        Some(Arc::new(move || {
            on_software.lighten_for_software_rendering();
        })),
    );
    let mode = boot.render_mode();
    if mode.software_rendering || mode.safe_render {
        desktop.lighten_for_software_rendering();
    }
    let fd_monitor = scd_boot::linux::start_fd_monitor(app.runtime());
    Registered { boot, fd_monitor }
}
