use std::sync::Arc;

use sc_api::Api;
use sc_app::{Builder, Config};
use sc_net::{HealthHandle, Net, NetConfig};
use sc_netcheck::NetCheckConfig;
use sc_scrobble::{LastfmKeys, ScrobbleConfig};
use sc_store::Store;
use scd_netprobe::{OsNetProbe, OsSystemProxy};

use crate::host::StartError;
use crate::setup::Setup;

const STATE_DIR: &str = "state";
const CLIENT_PREFIX: &str = "tauri";

pub fn register(app: &mut Builder, setup: Setup) -> Result<Option<HealthHandle>, StartError> {
    let store = Store::new(app.config().data_dir.join(STATE_DIR), app.runtime().clone());
    sc_settings::register(app, &store)?;
    scd_settings::register(app, &store)?;
    let net = Net::new(net_config(app.config()))?;
    sc_net::register(app, &net);
    let health = setup.health.then(|| net.start_health_on(app.runtime()));
    sc_netcheck::register(app, net.clone(), netcheck_config());
    let api = Api::new(net.clone(), setup.api);
    sc_api::register(app, &api);
    sc_auth::register(app, &store, &api)?;
    sc_scrobble::register(app, net, &store, scrobble_config(setup.scrobble))?;
    Ok(health)
}

fn net_config(config: &Config) -> NetConfig {
    let mut net = NetConfig::new(&config.data_dir, &config.cache_dir);
    net.client_prefix = CLIENT_PREFIX.to_owned();
    net.user_agent = format!("soundcloud-desktop-health/{}", config.version);
    net.app_version = config.version.clone();
    net.system_proxy = Some(Arc::new(OsSystemProxy::new()));
    net.dns_not_found_texts = scd_netprobe::dns_not_found_texts();
    net
}

fn netcheck_config() -> NetCheckConfig {
    NetCheckConfig {
        probe: Some(Arc::new(OsNetProbe::new())),
        ..NetCheckConfig::default()
    }
}

fn scrobble_config(endpoints: sc_scrobble::Endpoints) -> ScrobbleConfig {
    ScrobbleConfig {
        lastfm: lastfm_keys(),
        endpoints,
        ..ScrobbleConfig::default()
    }
}

fn lastfm_keys() -> Option<LastfmKeys> {
    Some(LastfmKeys {
        key: option_env!("LASTFM_API_KEY")?.to_owned(),
        secret: option_env!("LASTFM_API_SECRET")?.to_owned(),
    })
}
