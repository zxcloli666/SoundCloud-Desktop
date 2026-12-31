use std::sync::Arc;

use sc_api::Api;
use sc_app::Builder;
use sc_auth::Auth;
use sc_net::{HealthHandle, Net};
use sc_netcheck::NetCheck;
use sc_scrobble::Scrobbler;
use sc_settings::SettingsHandle;
use sc_store::Store;
use scd_call::{CallConfig, CallHandle};
use scd_settings::DesktopSettingsHandle;
use scd_updater::{UpdaterConfig, UpdaterHandle};
use scd_wallpaper::{WallpaperConfig, WallpaperHandle};

use crate::configs::{net_config, netcheck_config, scrobble_config};
use crate::device;
use crate::error::StartError;

pub struct Wiring {
    pub store: Store,
    pub settings: SettingsHandle,
    pub desktop: DesktopSettingsHandle,
    pub images_upstream: String,
    pub health: bool,
    pub updater: UpdaterConfig,
    pub wallpaper: WallpaperConfig,
    pub api: sc_api::Endpoints,
    pub call: CallConfig,
    pub scrobble: sc_scrobble::Endpoints,
    pub install: String,
    pub wallpaper_enabled: bool,
    pub updater_enabled: bool,
    pub call_proxy_enabled: bool,
}

pub struct Registered {
    pub net: Net,
    pub health: Option<HealthHandle>,
    pub wallpaper: Option<WallpaperHandle>,
    pub updater: Option<UpdaterHandle>,
    pub api: Api,
    pub auth: Auth,
    pub device_id: String,
    pub call: Option<CallHandle>,
    pub netcheck: NetCheck,
    pub scrobbler: Scrobbler,
}

pub fn register(app: &mut Builder, wiring: Wiring) -> Result<Registered, StartError> {
    let net = Net::new(net_config(app.config(), wiring.images_upstream))?;
    sc_net::register(app, &net);
    let wallpaper = if wiring.wallpaper_enabled {
        Some(scd_wallpaper::register(
            app,
            wiring.wallpaper,
            net.clone(),
            wiring.desktop.clone(),
        ))
    } else {
        drop(wiring.wallpaper);
        None
    };
    let health = wiring.health.then(|| net.start_health_on(app.runtime()));
    let skip_desktop = wiring.desktop.clone();
    let updater_cfg = wiring.updater.with_skipped_version(
        wiring.desktop.read(|s| s.skipped_update_version.clone()),
        move |version| {
            skip_desktop.update(|s| s.skipped_update_version = version);
        },
    );
    let updater = wiring
        .updater_enabled
        .then(|| scd_updater::register(app, updater_cfg, net.clone(), wiring.settings));
    let api = Api::new(net.clone(), wiring.api);
    sc_api::register(app, &wiring.store, &api)?;
    let auth = sc_auth::register(app, &wiring.store, &api)?;
    let device_id = device::id(&app.config().data_dir);
    let call = if wiring.call_proxy_enabled {
        Some(scd_call::register(
            app,
            &wiring.store,
            net.clone(),
            auth.clone(),
            device_id.clone(),
            wiring.call,
        )?)
    } else {
        None
    };
    let call_state: Option<sc_netcheck::CallStateFn> = match call.as_ref() {
        Some(call) => {
            let call_for_netcheck = call.clone();
            let state: sc_netcheck::CallStateFn = Arc::new(move || {
                let label = call_for_netcheck.state_label().to_owned();
                Box::pin(async move { Some(label) })
            });
            Some(state)
        }
        None => None,
    };
    let netcheck = sc_netcheck::register(
        app,
        net.clone(),
        netcheck_config(call_state, wiring.install),
    );
    let scrobbler = sc_scrobble::register(
        app,
        net.clone(),
        &wiring.store,
        scrobble_config(wiring.scrobble),
    )?;
    Ok(Registered {
        net,
        health,
        wallpaper,
        updater,
        api,
        auth,
        device_id,
        call,
        netcheck,
        scrobbler,
    })
}
