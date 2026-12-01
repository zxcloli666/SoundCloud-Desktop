use std::sync::{Arc, PoisonError};

use crate::catalog::{Catalog, CatalogTheme, load_catalog};
use crate::files::{FileStoreError, InstalledVersion};
use crate::manager::ThemesManager;
use crate::records::{has_update, is_revoked, rollback_target, with_version};
use crate::slices::{CatalogStatus, ThemeNoticeAction, ThemeNoticeKind};

impl ThemesManager {
    pub(crate) async fn refresh(self: &Arc<Self>, manual: bool) -> Result<(), String> {
        {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            if state.status == CatalogStatus::Loading {
                return Ok(());
            }
            state.status = CatalogStatus::Loading;
        }
        self.publish_catalog();

        match load_catalog(
            &self.fetcher,
            &self.raw_base,
            &self.data_dir,
            &self.app_version,
        )
        .await
        {
            Ok(catalog) => {
                let checked_at = self.clock.now_unix_ms();
                self.doc.update(|data| data.checked_at = checked_at);
                {
                    let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
                    state.catalog = Some(catalog.clone());
                    state.status = CatalogStatus::Ready;
                }
                self.publish_catalog();
                self.apply_catalog(&catalog, manual).await;
                Ok(())
            }
            Err(error) => {
                tracing::warn!(%error, "themes catalog check failed");
                {
                    let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
                    state.status = CatalogStatus::Error;
                }
                self.publish_catalog();
                Err(error)
            }
        }
    }

    async fn apply_catalog(self: &Arc<Self>, catalog: &Catalog, manual: bool) {
        let ids: Vec<String> = self.doc.read(|d| d.installed.keys().cloned().collect());
        for id in ids {
            let Some(theme) = self.doc.read(|d| d.installed.get(&id).cloned()) else {
                continue;
            };
            if is_revoked(Some(catalog), &id, &theme.current.hash) {
                self.emit_notice(
                    ThemeNoticeKind::Revoked,
                    Some(id.clone()),
                    Some(theme.current.name.clone()),
                    None,
                    &[],
                );
                if rollback_target(&theme, Some(catalog), &id, &self.app_version).is_some() {
                    self.rollback(&id, theme.pinned);
                } else {
                    self.uninstall(&id);
                }
                continue;
            }
            let Some(entry) = catalog.themes.iter().find(|item| item.id == id) else {
                continue;
            };
            if entry.hash == theme.current.hash {
                if theme.current.name != entry.name
                    || theme.current.version != entry.version
                    || theme.current.rev != entry.rev
                {
                    self.doc.update(|data| {
                        if let Some(stored) = data.installed.get_mut(&id) {
                            stored.current.name = entry.name.clone();
                            stored.current.version = entry.version.clone();
                            stored.current.rev = entry.rev.clone();
                        }
                    });
                    self.publish_installed();
                    self.publish_active_and_look();
                }
                continue;
            }
            let auto_update = self.doc.read(|d| d.auto_update);
            if !auto_update || theme.pinned || !has_update(&theme, entry, &self.app_version) {
                continue;
            }
            let in_trial = self
                .state
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .trial
                .as_ref()
                .is_some_and(|t| t.id == id);
            if in_trial {
                continue;
            }
            if let Err(err) = self.install_update(&id, entry, manual).await {
                tracing::info!(%id, %err, "theme auto-update skipped");
            }
        }
    }

    pub(crate) async fn update(self: &Arc<Self>, id: &str) -> Result<(), String> {
        let theme = self
            .doc
            .read(|d| d.installed.get(id).cloned())
            .ok_or_else(|| "theme not installed".to_owned())?;
        let entry = self.catalog_entry(id)?;
        if !has_update(&theme, &entry, &self.app_version) {
            return Ok(());
        }
        self.set_busy(Some(id.to_owned()))?;
        let result = self.install_update(id, &entry, true).await;
        self.set_busy(None).ok();
        result
    }

    async fn install_update(
        self: &Arc<Self>,
        id: &str,
        entry: &CatalogTheme,
        notify_download_error: bool,
    ) -> Result<(), String> {
        let version = match self
            .files
            .download_version(&self.fetcher, &self.raw_base, entry)
            .await
        {
            Ok(version) => version,
            Err(error) => {
                if notify_download_error || error.is_check() {
                    self.notify_file_error(&error, id, &entry.name);
                }
                return Err(error.to_string());
            }
        };
        let painted = {
            let persisted = self.doc.get();
            let in_trial = self
                .state
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .trial
                .is_some();
            persisted.active_id.as_deref() == Some(id) && persisted.enabled && !in_trial
        };
        if painted {
            let _ = self.sentinel.write_applying(id, &version.hash);
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            state.verifying = true;
            state.allow_rollback = true;
        }
        let now = self.clock.now_unix_ms();
        self.doc.update(|data| {
            if let Some(current) = data.installed.get(id).cloned() {
                data.installed
                    .insert(id.to_owned(), with_version(version, Some(&current), now));
            }
        });
        self.collect_garbage(false);
        self.publish_installed();
        self.publish_active_and_look();
        self.emit_notice(
            ThemeNoticeKind::Updated,
            Some(id.to_owned()),
            Some(entry.name.clone()),
            Some(ThemeNoticeAction::Rollback),
            &[],
        );
        Ok(())
    }

    pub(crate) async fn repair_missing(self: &Arc<Self>) {
        let entries: Vec<(String, InstalledVersion)> = self.doc.read(|data| {
            let mut out = Vec::new();
            for (id, theme) in &data.installed {
                out.push((id.clone(), theme.current.clone()));
                if let Some(prev) = &theme.previous {
                    out.push((id.clone(), prev.clone()));
                }
            }
            out
        });
        let mut repaired = false;
        for (id, version) in entries {
            if self.files.missing_files(&version)
                && self
                    .files
                    .repair(&self.fetcher, &self.raw_base, &id, &version)
                    .await
                    .is_ok()
            {
                repaired = true;
            }
        }
        if repaired {
            self.publish_active_and_look();
        }
    }

    pub(crate) fn catalog_entry(&self, id: &str) -> Result<CatalogTheme, String> {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .catalog
            .as_ref()
            .and_then(|c| c.themes.iter().find(|t| t.id == id).cloned())
            .ok_or_else(|| format!("theme {id} not found in catalog"))
    }

    pub(crate) fn set_busy(&self, next: Option<String>) -> Result<(), String> {
        {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            if next.is_some() && state.busy.is_some() {
                return Err("another theme operation is already in progress".to_owned());
            }
            state.busy = next;
        }
        self.publish_catalog();
        Ok(())
    }

    pub(crate) fn notify_file_error(&self, error: &FileStoreError, id: &str, name: &str) {
        let kind = if error.is_check() {
            ThemeNoticeKind::CheckFailed
        } else {
            ThemeNoticeKind::DownloadFailed
        };
        self.emit_notice(kind, Some(id.to_owned()), Some(name.to_owned()), None, &[]);
    }
}
