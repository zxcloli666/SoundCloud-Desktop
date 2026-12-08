use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use sc_app::{Builder, Event, FilePicker, Slice};
use sc_settings::SettingsHandle;
use sc_store::{Doc, Error as StoreError, Store};
use scd_instance::InstanceHandle;
use scd_settings::DesktopSettingsHandle;
use tokio::runtime::Handle;
use tokio::sync::watch;
use tokio::task::AbortHandle;

use crate::boot::open_doc;
use crate::catalog::{Catalog, read_cached_catalog};
use crate::custom_assets::{CSS_ASSETS_URL_PREFIX, assets_dir, list_assets};
use crate::dev_watch::{DevThemeSnapshot, load_dev_theme_snapshot};
use crate::files::{InstalledVersion, ThemeFileStore};
use crate::fonts::{FontSlice, build_font_slice};
use crate::look::{LookInput, LookSlice, ResolvedScheme, compute_look};
use crate::media::THEME_FILES_URL_PREFIX;
use crate::mini_player::{ActiveMiniPlayerSlice, LoadedMiniPlayerTheme, MINI_PLAYER_KEY};
use crate::records::PersistedThemes;
use crate::safe_mode::SafeOffSnapshot;
use crate::seams::{Clock, NetFetcher};
use crate::sentinel::Sentinel;
use crate::slices::{
    ACTIVE_KEY, ActiveThemeSlice, CATALOG_KEY, CSS_ASSETS_KEY, CUSTOM_CSS_KEY, CatalogSlice,
    CatalogStatus, CssAssetsSlice, CustomCssSlice, ERROR_KEY, FONT_KEY, INSTALLED_KEY,
    InstalledSlice, LOOK_KEY, NOTICE_EVENT, TRIAL_KEY, ThemeErrorSlice, ThemeNotice, TrialSlice,
};

pub(crate) struct ActiveTrial {
    pub id: String,
    pub version: InstalledVersion,
    pub until_ms: u64,
    pub remaining_secs: u32,
    pub total_secs: u32,
    pub epoch: u64,
    pub task: Option<AbortHandle>,
}

pub(crate) struct RuntimeState {
    pub catalog: Option<Catalog>,
    pub status: CatalogStatus,
    pub busy: Option<String>,
    pub trial: Option<ActiveTrial>,
    pub verifying: bool,
    pub allow_rollback: bool,
    pub settle_gen: u64,
    pub settle_task: Option<AbortHandle>,
    pub suppressed: bool,
    pub last_safe_off: Option<SafeOffSnapshot>,
    pub system_scheme: ResolvedScheme,
    pub cover_accent: Option<String>,
    pub last_error: Option<ThemeNotice>,
    pub dev_theme: Option<DevThemeSnapshot>,
    pub mini_player: Option<LoadedMiniPlayerTheme>,
    pub mini_player_source: Option<(String, String, Option<String>, u64)>,
    pub mini_player_rev: u64,
}

pub(crate) struct ThemeSlices {
    pub catalog: Slice<CatalogSlice>,
    pub installed: Slice<InstalledSlice>,
    pub active: Slice<ActiveThemeSlice>,
    pub trial: Slice<TrialSlice>,
    pub custom_css: Slice<CustomCssSlice>,
    pub css_assets: Slice<CssAssetsSlice>,
    pub font: Slice<FontSlice>,
    pub look: Slice<LookSlice>,
    pub mini_player: Slice<ActiveMiniPlayerSlice>,
    pub error: Slice<ThemeErrorSlice>,
    pub notice: Event<ThemeNotice>,
}

pub(crate) struct ThemesManager {
    pub data_dir: PathBuf,
    pub app_version: String,
    pub raw_base: String,
    pub dev_theme_dir: Option<PathBuf>,
    pub doc: Doc<PersistedThemes>,
    pub files: ThemeFileStore,
    pub sentinel: Sentinel,
    pub fetcher: NetFetcher,
    pub clock: Arc<dyn Clock>,
    pub picker: Arc<dyn FilePicker>,
    pub settings: SettingsHandle,
    pub desktop: DesktopSettingsHandle,
    pub runtime: Handle,
    pub slices: ThemeSlices,
    pub state: Mutex<RuntimeState>,
    pub publishing: Mutex<()>,
    pub trial_secs: u32,
    pub sentinel_settle: Duration,
    pub stop: watch::Sender<bool>,
}

pub(crate) struct ManagerParams {
    pub data_dir: PathBuf,
    pub app_version: String,
    pub raw_base: String,
    pub dev_theme_dir: Option<PathBuf>,
    pub fetcher: NetFetcher,
    pub clock: Arc<dyn Clock>,
    pub picker: Arc<dyn FilePicker>,
    pub settings: SettingsHandle,
    pub desktop: DesktopSettingsHandle,
    pub instance: InstanceHandle,
    pub trial_secs: u32,
    pub sentinel_settle: Duration,
}

impl ThemesManager {
    pub(crate) fn init(
        app: &mut Builder,
        store: &Store,
        params: ManagerParams,
    ) -> Result<(Arc<Self>, watch::Receiver<bool>), StoreError> {
        let doc = open_doc(store, &params.data_dir)?;
        let files = ThemeFileStore::new(&params.data_dir);
        let sentinel = Sentinel::new(&params.data_dir);
        let cached_catalog = read_cached_catalog(&params.data_dir, &params.app_version);
        let initial_assets = list_assets(&assets_dir(&params.data_dir));

        let desktop_now = params.desktop.get();
        let initial_font = build_font_slice(
            desktop_now.interface_font,
            &desktop_now.custom_font_name,
            &desktop_now.custom_font_file,
            None,
            None,
        );
        let initial_look = compute_look(LookInput {
            settings: &desktop_now,
            active_theme: None,
            system_scheme: ResolvedScheme::Dark,
            cover_accent: None,
        });

        let slices = ThemeSlices {
            catalog: app.slice(CATALOG_KEY, CatalogSlice::default()),
            installed: app.slice(INSTALLED_KEY, InstalledSlice::default()),
            active: app.slice(
                ACTIVE_KEY,
                ActiveThemeSlice {
                    id: None,
                    name: None,
                    version: None,
                    hash: None,
                    css: String::new(),
                    asset_base: THEME_FILES_URL_PREFIX.to_owned(),
                    trying: false,
                    verifying: false,
                },
            ),
            trial: app.slice(TRIAL_KEY, TrialSlice::default()),
            custom_css: app.slice(
                CUSTOM_CSS_KEY,
                CustomCssSlice {
                    css: String::new(),
                    enabled: desktop_now.custom_css_enabled,
                    suppressed: false,
                    blocked_count: 0,
                    asset_base: CSS_ASSETS_URL_PREFIX.to_owned(),
                },
            ),
            css_assets: app.slice(
                CSS_ASSETS_KEY,
                CssAssetsSlice {
                    items: initial_assets,
                },
            ),
            font: app.slice(FONT_KEY, initial_font),
            look: app.slice(LOOK_KEY, initial_look),
            mini_player: app.slice(MINI_PLAYER_KEY, ActiveMiniPlayerSlice::default()),
            error: app.slice(ERROR_KEY, ThemeErrorSlice::default()),
            notice: app.event(NOTICE_EVENT),
        };
        app.share(ACTIVE_KEY)
            .share(CUSTOM_CSS_KEY)
            .share(FONT_KEY)
            .share(LOOK_KEY)
            .share(MINI_PLAYER_KEY);

        let initial_dev = params
            .dev_theme_dir
            .as_deref()
            .and_then(|dir| load_dev_theme_snapshot(dir, 1));

        let (stop_tx, stop_rx) = watch::channel(false);
        let manager = Arc::new(Self {
            data_dir: params.data_dir,
            app_version: params.app_version,
            raw_base: params.raw_base,
            dev_theme_dir: params.dev_theme_dir,
            doc,
            files,
            sentinel,
            fetcher: params.fetcher,
            clock: params.clock,
            picker: params.picker,
            settings: params.settings,
            desktop: params.desktop,
            runtime: app.runtime().clone(),
            slices,
            publishing: Mutex::new(()),
            state: Mutex::new(RuntimeState {
                catalog: cached_catalog,
                status: CatalogStatus::Idle,
                busy: None,
                trial: None,
                verifying: false,
                allow_rollback: true,
                settle_gen: 0,
                settle_task: None,
                suppressed: false,
                last_safe_off: None,
                system_scheme: ResolvedScheme::Dark,
                cover_accent: None,
                last_error: None,
                dev_theme: initial_dev,
                mini_player: None,
                mini_player_source: None,
                mini_player_rev: 0,
            }),
            trial_secs: params.trial_secs,
            sentinel_settle: params.sentinel_settle,
            stop: stop_tx,
        });

        manager.boot(params.instance.slice().get().safe_mode);
        Ok((manager, stop_rx))
    }

    pub(crate) fn cancel_trial_task(&self) {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(trial) = state.trial.take()
            && let Some(task) = trial.task
        {
            task.abort();
        }
    }

    pub(crate) fn cancel_settle_task(&self) {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        state.settle_gen = state.settle_gen.wrapping_add(1);
        if let Some(task) = state.settle_task.take() {
            task.abort();
        }
    }

    pub(crate) fn shutdown(&self, hidden: bool) {
        let _ = self.stop.send(true);
        self.cancel_trial_task();
        self.cancel_settle_task();
        let _ = self
            .sentinel
            .clear_if_alive(hidden, self.clock.now_mono_ms());
    }
}
