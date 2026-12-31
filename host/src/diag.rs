use std::path::PathBuf;

use sc_api::Api;
use sc_app::Builder;
use sc_audio::Engine;
use sc_auth::Auth;
use sc_cache::Cache;
use sc_diag_app::{DiagConfig, DiagDeps, DiagHandle};
use sc_net::Net;
use sc_netcheck::NetCheck;
use sc_settings::SettingsHandle;

use crate::error::StartError;
use crate::setup::DiagSetup;

pub struct Wiring {
    pub log_dir: PathBuf,
    pub setup: DiagSetup,
    pub net: Net,
    pub api: Api,
    pub auth: Auth,
    pub settings: SettingsHandle,
    pub netcheck: NetCheck,
    pub cache: Cache,
    pub audio: Engine,
}

pub fn register(app: &mut Builder, wiring: Wiring) -> Result<DiagHandle, StartError> {
    let mut config = DiagConfig::new(
        app.config().data_dir.clone(),
        wiring.log_dir,
        scd_diag::app_meta(&app.config().version, wiring.setup.install),
    );
    config.downloads_dir = wiring.setup.downloads_dir;
    config.log_sink = wiring.setup.log_sink;
    let diag = sc_diag_app::register(
        app,
        config,
        DiagDeps {
            net: wiring.net,
            api: wiring.api,
            auth: wiring.auth,
            settings: wiring.settings,
            netcheck: Some(wiring.netcheck),
            cache: Some(wiring.cache),
        },
    )
    .map_err(StartError::Diag)?;
    diag.attach_audio(wiring.audio.stats(), wiring.audio.trace());
    scd_diag::register(app);
    Ok(diag)
}
