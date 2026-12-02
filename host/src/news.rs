use sc_app::{App, Builder};
use sc_news::{NewsConfig, NewsDeps};
use sc_settings::SettingsHandle;
use sc_store::Store;

use crate::error::StartError;
use crate::network::Registered;

pub fn register(
    app: &mut Builder,
    store: &Store,
    net: &Registered,
    settings: &SettingsHandle,
    config: NewsConfig,
) -> Result<(), StartError> {
    sc_news::register(
        app,
        NewsDeps {
            store: store.clone(),
            net: net.net.clone(),
            settings: settings.clone(),
            auth: net.auth.clone(),
        },
        config,
    )?;
    Ok(())
}

pub fn bind(app: &App) {
    sc_news::bind(app);
}
