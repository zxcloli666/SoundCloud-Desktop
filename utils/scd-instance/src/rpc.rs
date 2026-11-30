use sc_app::{App, Builder};
use sc_rpc::RpcError;
use serde::Deserialize;
use ts_rs::TS;

use crate::{InstanceHandle, InstanceLink};

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ParseLinkArgs {
    pub url: String,
}

pub(crate) fn register_methods(app: &mut Builder) {
    app.method("instance.take_pending", take_pending)
        .method("instance.parse_link", parse_link);
}

async fn take_pending(app: App, _: ()) -> Result<Option<InstanceLink>, RpcError> {
    Ok(app.state::<InstanceHandle>().take_pending())
}

async fn parse_link(_: App, args: ParseLinkArgs) -> Result<InstanceLink, RpcError> {
    crate::parse_link(&args.url).map_err(|err| RpcError::new("invalid_link", err.to_string()))
}
