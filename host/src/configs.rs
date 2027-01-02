use std::sync::Arc;

use sc_app::Config;
use sc_net::{FileVpnStorage, NetConfig};
use sc_netcheck::{CallStateFn, NetCheckConfig};
use sc_scrobble::{LastfmKeys, ScrobbleConfig};
use scd_keychain::KeychainHandle;
use scd_netprobe::{OsNetProbe, OsSystemProxy};

use crate::vpn::KeychainVpnKeyProvider;

const CLIENT_PREFIX: &str = "tauri";
const DEFAULT_VPN_VERIFY_KEYS: &str = "k1:y5hcLDVj45n+5e/AbMF367tBfoQMGAANrLQEeKtxUm8=";

pub(crate) fn net_config(
    config: &Config,
    images_upstream: String,
    keychain: KeychainHandle,
) -> NetConfig {
    let mut net = NetConfig::new(&config.data_dir, &config.cache_dir);
    net.images_upstream = images_upstream;
    net.client_prefix = CLIENT_PREFIX.to_owned();
    net.user_agent = format!("soundcloud-desktop-health/{}", config.version);
    net.app_version = config.version.clone();
    net.system_proxy = Some(Arc::new(OsSystemProxy::new()));
    net.dns_not_found_texts = scd_netprobe::dns_not_found_texts();
    net.vpn_storage = Some(Arc::new(FileVpnStorage::in_dir(&config.data_dir)));
    net.vpn_key_provider = Some(Arc::new(KeychainVpnKeyProvider::new(
        keychain,
        &config.data_dir,
    )));
    net.vpn_verify_keys = vpn_verify_keys();
    net
}

pub(crate) fn netcheck_config(call_state: CallStateFn, install: String) -> NetCheckConfig {
    NetCheckConfig {
        probe: Some(Arc::new(OsNetProbe::new())),
        call_state: Some(call_state),
        install,
        ..NetCheckConfig::default()
    }
}

pub(crate) fn scrobble_config(endpoints: sc_scrobble::Endpoints) -> ScrobbleConfig {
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

fn vpn_verify_keys() -> Option<String> {
    for name in ["VPN_VERIFY_KEYS", "SC_VPN_VERIFY_KEYS"] {
        if let Ok(keys) = std::env::var(name) {
            let trimmed = keys.trim();
            if !trimmed.is_empty() {
                return Some(trimmed.to_owned());
            }
        }
    }
    if let Some(keys) = option_env!("SC_VPN_VERIFY_KEYS") {
        let trimmed = keys.trim();
        if !trimmed.is_empty() {
            return Some(trimmed.to_owned());
        }
    }
    Some(DEFAULT_VPN_VERIFY_KEYS.to_owned())
}
