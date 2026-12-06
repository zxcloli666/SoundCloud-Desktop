use sc_app::{App, Builder};
use sc_rpc::RpcError;

use crate::UpdaterHandle;
use crate::status::UpdaterStatus;

pub(crate) fn register_methods(app: &mut Builder) {
    app.method("updater.check", check)
        .method("updater.install", install)
        .method("updater.cancel", cancel)
        .method("updater.dismiss", dismiss)
        .method("updater.open", open);
}

async fn check(app: App, _: ()) -> Result<UpdaterStatus, RpcError> {
    Ok(app.state::<UpdaterHandle>().check().await)
}

async fn install(app: App, _: ()) -> Result<UpdaterStatus, RpcError> {
    app.state::<UpdaterHandle>()
        .install()
        .ok_or_else(|| RpcError::new("not_available", "no installable update"))
}

async fn cancel(app: App, _: ()) -> Result<UpdaterStatus, RpcError> {
    Ok(app.state::<UpdaterHandle>().cancel())
}

async fn dismiss(app: App, _: ()) -> Result<UpdaterStatus, RpcError> {
    Ok(app.state::<UpdaterHandle>().dismiss())
}

async fn open(app: App, _: ()) -> Result<UpdaterStatus, RpcError> {
    Ok(app.state::<UpdaterHandle>().open())
}
