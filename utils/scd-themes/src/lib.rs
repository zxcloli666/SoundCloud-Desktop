mod boot;
pub mod catalog;
mod catalog_parse;
mod catalog_sync;
mod css_data_uri;
pub mod css_guard;
mod css_guard_checks;
pub mod css_rewrite;
mod css_strip;
mod css_token_types;
pub mod css_tokens;
mod css_tokens_scan;
pub mod custom_assets;
pub mod files;
mod files_download;
mod follow;
pub mod fonts;
mod handle;
mod image_sniff;
pub mod legacy;
pub mod look;
mod manager;
pub mod media;
mod ops;
mod pickers;
pub mod probe;
mod publish;
pub mod records;
mod rpc;
pub mod rules;
mod safe_mode;
pub mod seams;
pub mod sentinel;
pub mod slices;
pub mod svg_guard;
mod svg_scan;
mod trial;
mod verify;

#[cfg(test)]
mod tests;

use std::sync::Arc;
use std::time::Duration;

use sc_app::Builder;
use sc_net::Net;
use sc_settings::SettingsHandle;
use sc_store::{Error as StoreError, Store};
use scd_instance::InstanceHandle;
use scd_settings::DesktopSettingsHandle;

use crate::manager::{ManagerParams, ThemesManager};
use crate::seams::{Clock, DEFAULT_THEMES_RAW_BASE, NetFetcher, SystemClock};

pub use crate::custom_assets::{CSS_ASSETS_ROUTE, CSS_ASSETS_URL_PREFIX};
pub use crate::fonts::{FONTS_ROUTE, FONTS_URL_PREFIX};
pub use crate::handle::ThemesHandle;
pub use crate::media::{
    THEME_FILES_ROUTE, THEME_FILES_URL_PREFIX, THEME_PREVIEWS_ROUTE, THEME_PREVIEWS_URL_PREFIX,
    preview_url,
};
pub use crate::safe_mode::PanicResult;
pub use crate::slices::{
    ACTIVE_KEY, CATALOG_KEY, CSS_ASSETS_KEY, CUSTOM_CSS_KEY, ERROR_KEY, FONT_KEY, INSTALLED_KEY,
    LOOK_KEY, NOTICE_EVENT, TRIAL_KEY,
};

pub const DEFAULT_TRIAL_SECS: u32 = 20;
const DEFAULT_STARTUP_IDLE: Duration = Duration::from_secs(20);
const DEFAULT_CHECK_INTERVAL: Duration = Duration::from_secs(6 * 60 * 60);
const DEFAULT_CHECK_JITTER: Duration = Duration::from_secs(30 * 60);
const DEFAULT_SENTINEL_SETTLE: Duration = Duration::from_secs(8);

#[derive(Clone)]
pub struct ThemesConfig {
    pub raw_base: String,
    pub clock: Option<Arc<dyn Clock>>,
    pub startup_idle: Duration,
    pub check_interval: Duration,
    pub check_jitter: Duration,
    pub trial_secs: u32,
    pub sentinel_settle: Duration,
    pub background_sync: bool,
}

impl ThemesConfig {
    pub fn system() -> Self {
        Self {
            raw_base: DEFAULT_THEMES_RAW_BASE.to_owned(),
            clock: None,
            startup_idle: DEFAULT_STARTUP_IDLE,
            check_interval: DEFAULT_CHECK_INTERVAL,
            check_jitter: DEFAULT_CHECK_JITTER,
            trial_secs: DEFAULT_TRIAL_SECS,
            sentinel_settle: DEFAULT_SENTINEL_SETTLE,
            background_sync: true,
        }
    }

    pub fn with_raw_base(mut self, base: impl Into<String>) -> Self {
        self.raw_base = base.into();
        self
    }

    pub fn with_clock(mut self, clock: Arc<dyn Clock>) -> Self {
        self.clock = Some(clock);
        self
    }

    pub fn with_background_sync(mut self, enabled: bool) -> Self {
        self.background_sync = enabled;
        self
    }

    pub fn with_trial_secs(mut self, secs: u32) -> Self {
        self.trial_secs = secs;
        self
    }

    pub fn with_sentinel_settle(mut self, settle: Duration) -> Self {
        self.sentinel_settle = settle;
        self
    }
}

impl Default for ThemesConfig {
    fn default() -> Self {
        Self::system()
    }
}

#[allow(clippy::too_many_arguments)]
pub fn register(
    app: &mut Builder,
    config: ThemesConfig,
    store: &Store,
    net: Net,
    settings: SettingsHandle,
    desktop: DesktopSettingsHandle,
    instance: InstanceHandle,
) -> Result<ThemesHandle, StoreError> {
    let data_dir = app.config().data_dir.clone();
    let app_version = app.config().version.clone();
    let fetcher = NetFetcher::new(net, &config.raw_base);
    let clock = config.clock.unwrap_or_else(|| Arc::new(SystemClock::new()));
    let picker = app.ports().picker.clone();

    media::register_routes(app, &data_dir);

    let (manager, stop_rx) = ThemesManager::init(
        app,
        store,
        ManagerParams {
            data_dir,
            app_version,
            raw_base: config.raw_base,
            fetcher,
            clock: Arc::clone(&clock),
            picker,
            settings,
            desktop,
            instance: instance.clone(),
            trial_secs: config.trial_secs,
            sentinel_settle: config.sentinel_settle,
        },
    )?;

    media::register_preview_route(app, Arc::clone(&manager));

    follow::spawn_watcher(app, Arc::downgrade(&manager), instance, stop_rx.clone());
    if config.background_sync {
        follow::spawn_scheduler(
            app,
            Arc::downgrade(&manager),
            clock,
            config.startup_idle,
            config.check_interval,
            config.check_jitter,
            stop_rx,
        );
    }

    let handle = ThemesHandle::new(manager);
    app.provide(handle.clone());
    rpc::register_methods(app);
    Ok(handle)
}
