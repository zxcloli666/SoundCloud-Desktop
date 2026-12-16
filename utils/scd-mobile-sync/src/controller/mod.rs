mod flow;
mod runner;
mod state;

use std::sync::Arc;

use sc_app::{App, Builder};
use sc_rpc::RpcError;

use crate::backend::BackendPort;
use crate::bundle::Keys;
use crate::sandbox::Limits;
use crate::serial::SerialStore;
use crate::state::{MOBILE_SYNC_KEY, MobileSyncState};
use crate::window::WebViewPort;

pub use state::Controller;

pub type FinishHook = Arc<dyn Fn() + Send + Sync>;

pub struct Config {
    pub app_version: String,
    pub locale: String,
    pub keys: Keys,
    pub serial_store: SerialStore,
    pub limits: Limits,
    pub on_finish: Option<FinishHook>,
}

pub fn register(
    app: &mut Builder,
    config: Config,
    backend: Arc<dyn BackendPort>,
    webview: Arc<dyn WebViewPort>,
) -> Controller {
    let slice = app.slice(MOBILE_SYNC_KEY, MobileSyncState::default());
    let controller = Controller::new(config, backend, webview, app.runtime().clone(), slice);
    app.provide(controller.clone());
    app.method("mobile_sync.start", rpc_start);
    app.method("mobile_sync.done", rpc_done);
    app.method("mobile_sync.cancel", rpc_cancel);
    app.method("mobile_sync.dismiss", rpc_dismiss);
    controller
}

async fn rpc_start(app: App, _: ()) -> Result<MobileSyncState, RpcError> {
    app.state::<Controller>().start().await
}

async fn rpc_done(app: App, _: ()) -> Result<MobileSyncState, RpcError> {
    Ok(app.state::<Controller>().manual_done().await)
}

async fn rpc_cancel(app: App, _: ()) -> Result<MobileSyncState, RpcError> {
    Ok(app.state::<Controller>().cancel().await)
}

async fn rpc_dismiss(app: App, _: ()) -> Result<MobileSyncState, RpcError> {
    Ok(app.state::<Controller>().dismiss().await)
}

#[cfg(test)]
use crate::bundle::Bundle;

#[cfg(test)]
use crate::state::{Phase, SyncSnapshot};

#[cfg(test)]
use state::unix_now;

#[cfg(test)]
#[path = "../controller_tests.rs"]
mod tests;
