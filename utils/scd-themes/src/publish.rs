use std::sync::PoisonError;

use crate::css_guard::inspect_theme_css;
use crate::css_rewrite::{resolve_custom_assets, rewrite_theme_asset_urls, strip_remote_css};
use crate::custom_assets::{CSS_ASSETS_URL_PREFIX, assets_dir, list_assets};
use crate::dev_watch::DevThemeSnapshot;
use crate::files::InstalledVersion;
use crate::fonts::build_font_slice;
use crate::look::{LookInput, compute_look};
use crate::manager::ThemesManager;
use crate::media::{THEME_DEV_URL_PREFIX, THEME_FILES_URL_PREFIX};
use crate::records::active_theme;
use crate::slices::{
    ActiveThemeSlice, CatalogSlice, CssAssetsSlice, CustomCssSlice, InstalledSlice, TrialSlice,
    TrialState,
};

impl ThemesManager {
    pub(crate) fn publish_all(&self) {
        self.publish_catalog();
        self.publish_installed();
        self.publish_active_and_look();
        self.publish_trial();
        self.publish_custom_css();
        self.publish_css_assets();
    }

    pub(crate) fn publish_catalog(&self) {
        let persisted = self.doc.get();
        let state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        let slice = match &state.catalog {
            Some(catalog) => CatalogSlice {
                status: state.status,
                checked_at: persisted.checked_at,
                rev: Some(catalog.rev.clone()),
                generated: Some(catalog.generated.clone()),
                themes: catalog.themes.clone(),
                revoked: catalog.revoked.clone(),
                busy: state.busy.clone(),
            },
            None => CatalogSlice {
                status: state.status,
                checked_at: persisted.checked_at,
                rev: None,
                generated: None,
                themes: Vec::new(),
                revoked: Vec::new(),
                busy: state.busy.clone(),
            },
        };
        self.slices.catalog.set_if_changed(slice);
    }

    pub(crate) fn publish_installed(&self) {
        let persisted = self.doc.get();
        self.slices.installed.set_if_changed(InstalledSlice {
            items: persisted.installed,
            active_id: persisted.active_id,
            enabled: persisted.enabled,
            auto_update: persisted.auto_update,
        });
    }

    pub(crate) fn publish_trial(&self) {
        let state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        let active = state.trial.as_ref().map(|trial| TrialState {
            id: trial.id.clone(),
            name: trial.version.name.clone(),
            version: trial.version.version.clone(),
            hash: trial.version.hash.clone(),
            until_ms: trial.until_ms,
            remaining_secs: trial.remaining_secs,
            total_secs: trial.total_secs,
        });
        self.slices.trial.set_if_changed(TrialSlice { active });
    }

    pub(crate) fn publish_active_and_look(&self) {
        let _publishing = self
            .publishing
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let persisted = self.doc.get();
        let desktop = self.desktop.get();
        let (effective, dev_snap, trying, verifying, system_scheme, cover_accent) = {
            let state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            let dev = (!state.suppressed)
                .then(|| state.dev_theme.clone())
                .flatten();
            let chosen = if state.suppressed {
                None
            } else if let Some(d) = &dev {
                Some((d.id.clone(), d.version.clone(), false))
            } else if let Some(trial) = &state.trial {
                Some((trial.id.clone(), trial.version.clone(), true))
            } else {
                active_theme(&persisted, &self.app_version)
                    .map(|(id, theme)| (id.to_owned(), theme.current.clone(), false))
            };
            (
                chosen
                    .as_ref()
                    .map(|(id, ver, _)| (id.clone(), ver.clone())),
                dev,
                chosen.as_ref().is_some_and(|(_, _, is_trial)| *is_trial),
                state.verifying,
                state.system_scheme,
                state.cover_accent.clone(),
            )
        };

        let active_slice = match &effective {
            Some((id, version)) => {
                let css = match &dev_snap {
                    Some(dev) => self.guarded_dev_css(dev).unwrap_or_default(),
                    None => self.guarded_theme_css(version).unwrap_or_default(),
                };
                let asset_base = if dev_snap.is_some() {
                    THEME_DEV_URL_PREFIX.to_owned()
                } else {
                    THEME_FILES_URL_PREFIX.to_owned()
                };
                ActiveThemeSlice {
                    id: Some(id.clone()),
                    name: Some(version.name.clone()),
                    version: Some(version.version.clone()),
                    hash: Some(version.hash.clone()),
                    css,
                    asset_base,
                    trying,
                    verifying: !trying && verifying && dev_snap.is_none(),
                }
            }
            None => ActiveThemeSlice {
                id: None,
                name: None,
                version: None,
                hash: None,
                css: String::new(),
                asset_base: THEME_FILES_URL_PREFIX.to_owned(),
                trying: false,
                verifying: false,
            },
        };
        let active_ver = effective.as_ref().map(|(_, ver)| ver);
        let font = build_font_slice(
            desktop.interface_font,
            &desktop.custom_font_name,
            &desktop.custom_font_file,
            active_ver.and_then(|v| v.font.as_deref()),
            active_ver.map(|v| v.name.as_str()),
        );
        let look = compute_look(LookInput {
            settings: &desktop,
            active_theme: active_ver,
            system_scheme,
            cover_accent: cover_accent.as_deref(),
        });
        self.slices.active.set_if_changed(active_slice);
        self.slices.font.set_if_changed(font);
        self.slices.look.set_if_changed(look);
        self.sync_mini_player_theme(effective.as_ref(), dev_snap.as_ref());
    }

    pub(crate) fn publish_custom_css(&self) {
        let _publishing = self
            .publishing
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let desktop = self.desktop.get();
        let suppressed = self
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .suppressed;
        let stripped = strip_remote_css(&desktop.custom_css);
        let css = if desktop.custom_css_enabled && !suppressed {
            resolve_custom_assets(&stripped.css, CSS_ASSETS_URL_PREFIX)
        } else {
            String::new()
        };
        self.slices.custom_css.set_if_changed(CustomCssSlice {
            css,
            enabled: desktop.custom_css_enabled,
            suppressed,
            blocked_count: stripped.blocked,
            asset_base: CSS_ASSETS_URL_PREFIX.to_owned(),
        });
    }

    pub(crate) fn publish_css_assets(&self) {
        let items = list_assets(&assets_dir(&self.data_dir));
        self.slices
            .css_assets
            .set_if_changed(CssAssetsSlice { items });
    }

    pub(crate) fn guarded_dev_css(&self, dev: &DevThemeSnapshot) -> Option<String> {
        let asset_keys: Vec<&str> = dev
            .version
            .files
            .assets
            .keys()
            .map(String::as_str)
            .collect();
        if !inspect_theme_css(&dev.css_raw, &asset_keys)
            .errors
            .is_empty()
        {
            return None;
        }
        let rev = dev.revision;
        Some(rewrite_theme_asset_urls(&dev.css_raw, |name| {
            dev.version
                .files
                .assets
                .get(name)
                .map(|file| format!("{THEME_DEV_URL_PREFIX}{file}?v={rev}"))
                .unwrap_or_default()
        }))
    }

    pub(crate) fn guarded_theme_css(&self, version: &InstalledVersion) -> Option<String> {
        let source = self.files.read_css(&version.files.css).ok()?;
        let asset_keys: Vec<&str> = version.files.assets.keys().map(String::as_str).collect();
        if !inspect_theme_css(&source, &asset_keys).errors.is_empty() {
            return None;
        }
        Some(rewrite_theme_asset_urls(&source, |name| {
            version
                .files
                .assets
                .get(name)
                .map(|local| format!("{THEME_FILES_URL_PREFIX}{local}"))
                .unwrap_or_default()
        }))
    }

    pub(crate) fn current_installed_version(&self) -> Option<InstalledVersion> {
        let persisted = self.doc.get();
        let state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        if state.suppressed {
            return None;
        }
        if let Some(trial) = &state.trial {
            return Some(trial.version.clone());
        }
        active_theme(&persisted, &self.app_version).map(|(_, theme)| theme.current.clone())
    }
}
