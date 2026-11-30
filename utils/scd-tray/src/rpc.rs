use sc_app::{App, Builder};
use sc_rpc::RpcError;

use crate::{TrayHandle, TrayStatus};

pub(crate) fn register_methods(app: &mut Builder) {
    app.method("tray.status", status)
        .method("tray.show_window", show_window)
        .method("tray.hide_popover", hide_popover);
}

async fn status(app: App, _: ()) -> Result<TrayStatus, RpcError> {
    Ok(app.state::<TrayHandle>().status())
}

async fn show_window(app: App, _: ()) -> Result<(), RpcError> {
    app.state::<TrayHandle>().show_window();
    Ok(())
}

async fn hide_popover(app: App, _: ()) -> Result<(), RpcError> {
    app.state::<TrayHandle>().hide_popover();
    Ok(())
}
