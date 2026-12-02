use sc_app::Builder;
use scd_instance::InstanceHandle;
use scd_tray::{TrayAction, TrayHandle};
use scd_updater::UpdaterHandle;
use tokio::task::AbortHandle;

pub fn follow(
    app: &Builder,
    updater: UpdaterHandle,
    instance: InstanceHandle,
    tray: TrayHandle,
) -> AbortHandle {
    let mut ready = updater.ready();
    app.runtime()
        .spawn(async move {
            if ready.wait_for(|ready| *ready).await.is_err() {
                return;
            }
            instance.shutdown();
            if let Err(error) = updater.relaunch() {
                tracing::warn!(%error, "updated app did not start");
            }
            tray.trigger_action(TrayAction::Quit);
        })
        .abort_handle()
}
