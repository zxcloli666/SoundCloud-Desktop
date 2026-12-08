use sc_app::Builder;
use sc_settings::SettingsHandle;
use scd_autostart::AutostartHandle;
use scd_boot::BootHandle;
use scd_instance::InstanceHandle;
use scd_settings::DesktopSettingsHandle;
use scd_themes::ThemesHandle;
use scd_tray::{TrayAction, TrayHandle};
use scd_updater::UpdaterHandle;
use tokio::task::AbortHandle;

pub struct UpdateFollow {
    pub updater: UpdaterHandle,
    pub boot: BootHandle,
    pub instance: InstanceHandle,
    pub tray: TrayHandle,
    pub themes: ThemesHandle,
    pub settings: SettingsHandle,
    pub desktop: DesktopSettingsHandle,
    pub autostart: AutostartHandle,
}

pub fn follow(app: &Builder, deps: UpdateFollow) -> AbortHandle {
    let mut ready = deps.updater.ready();
    app.runtime()
        .spawn(async move {
            if ready.wait_for(|ready| *ready).await.is_err() {
                return;
            }
            let _ = deps.settings.flush().await;
            let _ = deps.desktop.flush().await;
            let _ = deps.autostart.flush().await;
            deps.tray.persist_popover_position();
            deps.themes.shutdown();
            deps.instance.shutdown();
            if let Err(error) = deps
                .updater
                .relaunch_with_env(deps.boot.saved_env().entries())
            {
                tracing::warn!(%error, "updated app did not start");
            }
            deps.tray.trigger_action(TrayAction::Quit);
        })
        .abort_handle()
}
