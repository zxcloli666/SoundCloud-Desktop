use sc_app::{App, Builder};
use sc_rpc::RpcError;
use serde::Deserialize;
use ts_rs::TS;

use crate::{CallHandle, CallState, SetEnabledError};

pub const STAR_REQUIRED: &str = "star_required";

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct CallSetEnabledArgs {
    pub enabled: bool,
}

pub(crate) fn register_methods(app: &mut Builder) {
    app.method("call.get", get)
        .method("call.set_enabled", set_enabled)
        .method("call.device_id", device_id);
}

async fn get(app: App, _: ()) -> Result<CallState, RpcError> {
    Ok(app.state::<CallHandle>().state())
}

async fn set_enabled(app: App, args: CallSetEnabledArgs) -> Result<CallState, RpcError> {
    app.state::<CallHandle>()
        .set_enabled(args.enabled)
        .await
        .map_err(|error| match error {
            SetEnabledError::StarRequired => RpcError::new(
                STAR_REQUIRED,
                "STAR subscription is required to disable the call proxy",
            ),
            SetEnabledError::Store(message) => RpcError::internal(message),
        })
}

async fn device_id(app: App, _: ()) -> Result<String, RpcError> {
    Ok(app.state::<CallHandle>().device_id().to_owned())
}
