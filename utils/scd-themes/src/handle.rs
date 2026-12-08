use std::path::PathBuf;
use std::sync::{Arc, PoisonError};

use sc_app::PickText;

use crate::custom_assets::CssAssetItem;
use crate::fonts::{FontSlice, fonts_dir, is_safe_font_file};
use crate::look::{LookSlice, ResolvedScheme};
use crate::manager::ThemesManager;
use crate::mini_player::{ActiveMiniPlayerSlice, LoadedMiniPlayerTheme};
use crate::probe::{ProbeReport, ProbeVerdict};
use crate::rules::is_theme_asset_name;
use crate::safe_mode::PanicResult;
use crate::slices::{
    ActiveThemeSlice, CatalogSlice, CssAssetsSlice, CustomCssSlice, InstalledSlice,
    ThemeErrorSlice, TrialSlice,
};

#[derive(Clone)]
pub struct ThemesHandle {
    manager: Arc<ThemesManager>,
}

impl ThemesHandle {
    pub(crate) fn new(manager: Arc<ThemesManager>) -> Self {
        Self { manager }
    }

    pub async fn refresh(&self, manual: bool) -> Result<(), String> {
        self.manager.refresh(manual).await
    }

    pub async fn install(&self, id: &str) -> Result<(), String> {
        self.manager.install(id).await
    }

    pub async fn activate(&self, id: &str) -> Result<(), String> {
        self.manager.activate(id).await
    }

    pub async fn start_trial(&self, id: &str) -> Result<(), String> {
        self.manager.start_trial(id).await
    }

    pub fn keep_trial(&self) {
        self.manager.keep_trial();
    }

    pub fn revert_trial(&self) {
        self.manager.revert_trial();
    }

    pub fn deactivate(&self) {
        self.manager.deactivate();
    }

    pub fn uninstall(&self, id: &str) {
        self.manager.uninstall(id);
    }

    pub async fn update(&self, id: &str) -> Result<(), String> {
        self.manager.update(id).await
    }

    pub fn rollback(&self, id: &str, pinned: bool) {
        self.manager.rollback(id, pinned);
    }

    pub fn set_enabled(&self, enabled: bool) {
        self.manager.set_enabled(enabled);
    }

    pub fn set_pinned(&self, id: &str, pinned: bool) {
        self.manager.set_pinned(id, pinned);
    }

    pub fn set_auto_update(&self, auto_update: bool) {
        self.manager.set_auto_update(auto_update);
    }

    pub fn report_alive(&self, alive: bool) {
        self.manager.report_alive(alive);
    }

    pub fn mark_reload(&self) -> bool {
        self.manager.mark_reload()
    }

    pub fn submit_probe(&self, report: &ProbeReport) -> ProbeVerdict {
        self.manager.submit_probe(report)
    }

    pub fn set_system_scheme(&self, scheme: ResolvedScheme) {
        self.manager.set_system_scheme(scheme);
    }

    pub fn set_cover_accent(&self, accent: Option<String>) {
        self.manager.set_cover_accent(accent);
    }

    pub fn panic_toggle(&self) -> PanicResult {
        self.manager.panic_toggle()
    }

    pub async fn pick_css_asset(&self, pick: PickText) -> Result<Option<CssAssetItem>, String> {
        self.manager.pick_css_asset(pick).await
    }

    pub fn remove_css_asset(&self, name: &str) -> Result<(), String> {
        self.manager.remove_css_asset(name)
    }

    pub async fn pick_font(&self, pick: PickText) -> Result<Option<FontSlice>, String> {
        self.manager.pick_font(pick).await
    }

    pub fn remove_font(&self) -> FontSlice {
        self.manager.remove_font()
    }

    pub fn clear_error(&self) {
        self.manager.clear_error();
    }

    pub fn catalog(&self) -> CatalogSlice {
        self.manager.slices.catalog.get()
    }

    pub fn installed(&self) -> InstalledSlice {
        self.manager.slices.installed.get()
    }

    pub fn active(&self) -> ActiveThemeSlice {
        self.manager.slices.active.get()
    }

    pub fn trial(&self) -> TrialSlice {
        self.manager.slices.trial.get()
    }

    pub fn custom_css(&self) -> CustomCssSlice {
        self.manager.slices.custom_css.get()
    }

    pub fn css_assets(&self) -> CssAssetsSlice {
        self.manager.slices.css_assets.get()
    }

    pub fn font(&self) -> FontSlice {
        self.manager.slices.font.get()
    }

    pub fn look(&self) -> LookSlice {
        self.manager.slices.look.get()
    }

    pub fn mini_player_slice(&self) -> ActiveMiniPlayerSlice {
        self.manager.slices.mini_player.get()
    }

    pub fn active_mini_player(&self) -> Option<LoadedMiniPlayerTheme> {
        self.manager
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .mini_player
            .clone()
    }

    pub fn reload_dev_theme(&self) -> bool {
        self.manager.reload_dev_theme()
    }

    pub fn active_theme_font_files(&self) -> Vec<PathBuf> {
        {
            let state = self
                .manager
                .state
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            if !state.suppressed
                && let Some(dev) = &state.dev_theme
            {
                return dev
                    .version
                    .files
                    .assets
                    .values()
                    .filter(|name| {
                        name.ends_with(".woff2")
                            || name.ends_with(".woff")
                            || name.ends_with(".ttf")
                            || name.ends_with(".otf")
                    })
                    .map(|name| dev.assets_dir.join(name))
                    .filter(|path| path.is_file())
                    .collect();
            }
        }
        let Some(version) = self.manager.current_installed_version() else {
            return Vec::new();
        };
        let dir = self.manager.files.dir();
        version
            .files
            .assets
            .values()
            .filter(|name| {
                name.ends_with(".woff2")
                    || name.ends_with(".woff")
                    || name.ends_with(".ttf")
                    || name.ends_with(".otf")
            })
            .map(|name| dir.join(name))
            .filter(|path| path.is_file())
            .collect()
    }

    pub fn active_theme_asset(&self, name: &str) -> Option<Vec<u8>> {
        if !is_theme_asset_name(name) {
            return None;
        }
        {
            let state = self
                .manager
                .state
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            if !state.suppressed
                && let Some(dev) = &state.dev_theme
            {
                return std::fs::read(dev.assets_dir.join(name)).ok();
            }
        }
        let version = self.manager.current_installed_version()?;
        let local = version.files.assets.get(name)?;
        std::fs::read(self.manager.files.dir().join(local)).ok()
    }

    pub fn custom_font_path(&self) -> Option<PathBuf> {
        let font = self.font();
        if font.font != scd_settings::InterfaceFont::Custom || !is_safe_font_file(&font.custom_file)
        {
            return None;
        }
        let path = fonts_dir(&self.manager.data_dir).join(&font.custom_file);
        path.is_file().then_some(path)
    }

    pub fn app_version(&self) -> &str {
        &self.manager.app_version
    }

    pub fn is_catalog_stale(&self, max_age_ms: u64) -> bool {
        let cat = self.manager.slices.catalog.get();
        if cat.status == crate::slices::CatalogStatus::Loading {
            return false;
        }
        if cat.themes.is_empty() || cat.checked_at == 0 {
            return true;
        }
        self.manager
            .clock
            .now_unix_ms()
            .saturating_sub(cat.checked_at)
            >= max_age_ms
    }

    pub fn error(&self) -> ThemeErrorSlice {
        self.manager.slices.error.get()
    }

    pub fn shutdown(&self) {
        self.manager.shutdown(false);
    }

    pub fn shutdown_with_visibility(&self, hidden: bool) {
        self.manager.shutdown(hidden);
    }
}
