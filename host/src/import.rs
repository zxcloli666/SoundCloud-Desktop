use std::sync::Arc;

use sc_api::Api;
use sc_app::Builder;
use sc_auth::Auth;
use sc_import::{Deps, Endpoints, Import, SystemClock, Timing, TokenVault};
use sc_library::Library;
use sc_net::Net;
use sc_notify::Notifier;
use sc_settings::SettingsHandle;
use sc_store::Store;
use scd_keychain::KeychainHandle;

use crate::error::StartError;

const TOKEN_PREFIX: &str = "import-ym-";

pub struct Wiring {
    pub store: Store,
    pub net: Net,
    pub api: Api,
    pub auth: Auth,
    pub library: Library,
    pub settings: SettingsHandle,
    pub notifier: Arc<dyn Notifier>,
    pub keychain: KeychainHandle,
}

pub fn register(app: &mut Builder, wiring: Wiring) -> Result<Import, StartError> {
    let deps = Deps {
        store: wiring.store,
        net: wiring.net,
        api: wiring.api,
        auth: wiring.auth,
        library: wiring.library,
        settings: wiring.settings,
        notifier: wiring.notifier,
        vault: Arc::new(KeychainTokens(wiring.keychain)),
        clock: Arc::new(SystemClock),
        endpoints: Endpoints::default(),
        timing: Timing::default(),
    };
    Ok(sc_import::register(app, deps)?)
}

fn token_entry(account: &str) -> String {
    format!("{TOKEN_PREFIX}{}", account.replace(':', "-"))
}

struct KeychainTokens(KeychainHandle);

impl TokenVault for KeychainTokens {
    fn load(&self, account: &str) -> Result<Option<String>, String> {
        let Some(secret) = self
            .0
            .get_secret(&token_entry(account))
            .map_err(|error| error.to_string())?
        else {
            return Ok(None);
        };
        String::from_utf8(secret.to_vec())
            .map(Some)
            .map_err(|_| "the stored token is not text".to_owned())
    }

    fn save(&self, account: &str, token: &str) -> Result<(), String> {
        self.0
            .set_secret(&token_entry(account), token.as_bytes())
            .map_err(|error| error.to_string())
    }

    fn clear(&self, account: &str) -> Result<(), String> {
        self.0
            .delete_secret(&token_entry(account))
            .map_err(|error| error.to_string())
    }
}
