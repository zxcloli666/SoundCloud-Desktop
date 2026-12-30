use sc_app::{App, Builder};
use sc_rpc::RpcError;
use serde::Deserialize;
use ts_rs::TS;

use crate::UpdaterHandle;
use crate::status::UpdaterStatus;

#[derive(Debug, Default, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct SkipVersionArgs {
    #[serde(default)]
    #[ts(optional)]
    pub version: Option<String>,
}

pub(crate) fn register_methods(app: &mut Builder) {
    app.method("updater.check", check)
        .method("updater.install", install)
        .method("updater.cancel", cancel)
        .method("updater.dismiss", dismiss)
        .method("updater.open", open)
        .method("updater.skip_version", skip_version)
        .method("update.skip_version", skip_version);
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

async fn skip_version(app: App, args: Option<SkipVersionArgs>) -> Result<UpdaterStatus, RpcError> {
    Ok(app
        .state::<UpdaterHandle>()
        .skip_version(args.and_then(|a| a.version)))
}
