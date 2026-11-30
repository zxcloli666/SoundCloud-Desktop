use sc_app::{App, Builder};
use sc_rpc::RpcError;

use crate::{KeychainHandle, KeychainStatus};

pub(crate) fn register_methods(app: &mut Builder) {
    app.method("keychain.status", status)
        .method("keychain.retry", retry);
}

async fn status(app: App, _: ()) -> Result<KeychainStatus, RpcError> {
    Ok(app.state::<KeychainHandle>().status())
}

async fn retry(app: App, _: ()) -> Result<KeychainStatus, RpcError> {
    let handle = app.state::<KeychainHandle>();
    handle.allow();
    Ok(handle.status())
}
