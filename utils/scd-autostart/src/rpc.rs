use sc_app::{App, Builder};
use sc_rpc::RpcError;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{AutostartHandle, AutostartState};

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct AutostartSetEnabledArgs {
    pub enabled: bool,
    #[serde(default)]
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct AutostartSetMinimizedArgs {
    #[serde(alias = "startMinimized")]
    pub start_minimized: bool,
}

pub(crate) fn register_methods(app: &mut Builder) {
    app.method("autostart.get", get)
        .method("autostart.set_enabled", set_enabled)
        .method("autostart.set_minimized", set_minimized);
}

async fn get(app: App, _: ()) -> Result<AutostartState, RpcError> {
    Ok(app.state::<AutostartHandle>().get_async().await)
}

async fn set_enabled(app: App, args: AutostartSetEnabledArgs) -> Result<AutostartState, RpcError> {
    app.state::<AutostartHandle>()
        .set_enabled(args.enabled, &args.reason)
        .await
        .map_err(|err| RpcError::new(RpcError::INTERNAL, err))
}

async fn set_minimized(
    app: App,
    args: AutostartSetMinimizedArgs,
) -> Result<AutostartState, RpcError> {
    Ok(app
        .state::<AutostartHandle>()
        .set_minimized(args.start_minimized))
}
