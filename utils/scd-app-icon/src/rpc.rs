use sc_app::{App, Builder, PickText};
use sc_rpc::RpcError;
use serde::Deserialize;
use ts_rs::TS;

use crate::{AppIconError, AppIconHandle, AppIconState};

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AppIconPick {
    #[serde(default)]
    #[ts(optional)]
    pub dialog: Option<PickText>,
}

pub(crate) fn register_methods(app: &mut Builder) {
    app.method("app_icon.pick", pick)
        .method("app_icon.reset", reset);
}

async fn pick(app: App, args: AppIconPick) -> Result<Option<AppIconState>, RpcError> {
    app.state::<AppIconHandle>()
        .pick(args.dialog.unwrap_or_default())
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
            AppIconError::Pick(error) => return RpcError::from(error.clone()),
        };
        RpcError::new(code, error.to_string())
    }
}
