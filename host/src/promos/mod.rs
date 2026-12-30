mod fetch;
#[cfg(test)]
mod tests;
mod types;

use sc_app::{App, Builder};
use sc_net::Net;
use sc_rpc::RpcError;

pub use self::fetch::PromoFetcher;
pub use self::types::PromoListResponse;

pub fn register(app: &mut Builder, net: Net) {
    let cache_dir = app.config().cache_dir.clone();
    app.provide(PromoFetcher::new(net, &cache_dir));
    app.method("promo.list", list_promos);
}

async fn list_promos(app: App, _: ()) -> Result<PromoListResponse, RpcError> {
    let fetcher = app.state::<PromoFetcher>().clone();
    Ok(fetcher.list().await)
}
