use sc_app::{App, Builder};
use sc_rpc::RpcError;
use serde::Deserialize;
use ts_rs::TS;

use crate::{AppIconError, AppIconHandle, AppIconState};

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AppIconSetArgs {
    pub path: String,
}

pub(crate) fn register_methods(app: &mut Builder) {
    app.method("app_icon.set", set)
        .method("app_icon.reset", reset);
}

async fn set(app: App, args: AppIconSetArgs) -> Result<AppIconState, RpcError> {
    app.state::<AppIconHandle>()
        .set_from_path(args.path)
        .await
        .map_err(RpcError::from)
}

async fn reset(app: App, _: ()) -> Result<AppIconState, RpcError> {
    app.state::<AppIconHandle>()
        .reset()
        .await
        .map_err(RpcError::from)
}

impl From<AppIconError> for RpcError {
    fn from(error: AppIconError) -> Self {
        let code = match &error {
            AppIconError::Empty => "empty",
            AppIconError::TooLarge => "too_large",
            AppIconError::UnsupportedFormat => "unsupported_format",
            AppIconError::InvalidImage(_) => "invalid_image",
            AppIconError::Io(_) => "io",
        };
        RpcError::new(code, error.to_string())
    }
}
