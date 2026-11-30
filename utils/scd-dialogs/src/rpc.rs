use sc_app::{App, Builder};
use sc_rpc::RpcError;
use serde::Deserialize;
use ts_rs::TS;

use crate::{DialogError, DialogsHandle, PickPurpose, SavePurpose};

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DialogPickArgs {
    pub purpose: PickPurpose,
    #[serde(default)]
    #[ts(optional)]
    pub title: Option<String>,
    #[serde(default)]
    #[ts(optional)]
    pub label: Option<String>,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DialogSaveArgs {
    pub purpose: SavePurpose,
    #[serde(default)]
    #[ts(optional)]
    pub name: Option<String>,
    #[serde(default)]
    #[ts(optional)]
    pub title: Option<String>,
    #[serde(default)]
    #[ts(optional)]
    pub label: Option<String>,
}

pub(crate) fn register_methods(app: &mut Builder) {
    app.method("dialogs.pick", pick)
        .method("dialogs.save", save);
}

async fn pick(app: App, args: DialogPickArgs) -> Result<Vec<String>, RpcError> {
    app.state::<DialogsHandle>()
        .pick(args.purpose, args.title.as_deref(), args.label.as_deref())
        .await
        .map_err(RpcError::from)
}

async fn save(app: App, args: DialogSaveArgs) -> Result<Option<String>, RpcError> {
    app.state::<DialogsHandle>()
        .save(
            &args.purpose,
            args.name.as_deref(),
            args.title.as_deref(),
            args.label.as_deref(),
        )
        .await
        .map_err(RpcError::from)
}

impl From<DialogError> for RpcError {
    fn from(error: DialogError) -> Self {
        match error {
            DialogError::Busy => RpcError::new(crate::BUSY, "another dialog is already open"),
            DialogError::Unavailable(message) => RpcError::new(crate::UNAVAILABLE, message),
            DialogError::BadArgs(message) => RpcError::new(RpcError::BAD_ARGS, message),
        }
    }
}
