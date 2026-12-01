use std::sync::{Arc, PoisonError};

use crate::manager::ThemesManager;
use crate::records::{is_broken, rolled_back, with_version};

impl ThemesManager {
    pub(crate) async fn install(self: &Arc<Self>, id: &str) -> Result<(), String> {
        let entry = self.catalog_entry(id)?;
        if !entry.compatible {
            return Err("theme requires a newer app version".to_owned());
        }
        self.set_busy(Some(id.to_owned()))?;
        let download = self
            .files
            .download_version(&self.fetcher, &self.raw_base, &entry)
            .await;
        self.set_busy(None).ok();
        let version = match download {
            Ok(version) => version,
            Err(error) => {
                self.notify_file_error(&error, id, &entry.name);
                return Err(error.to_string());
            }
        };
        let now = self.clock.now_unix_ms();
        self.doc.update(|data| {
            let current = data.installed.get(id);
            let next = with_version(version, current, now);
            data.installed.insert(id.to_owned(), next);
        });
        self.collect_garbage(false);
        self.publish_installed();
        Ok(())
    }

    pub(crate) async fn activate(self: &Arc<Self>, id: &str) -> Result<(), String> {
        let existing = self.doc.read(|d| d.installed.get(id).cloned());
        if let Some(theme) = &existing {
            if is_broken(theme, &theme.current.hash, &self.app_version) {
                return Err("theme is marked broken for this app version".to_owned());
            }
        } else {
            self.install(id).await?;
        }
        let Some(theme) = self.doc.read(|d| d.installed.get(id).cloned()) else {
            return Err("theme not installed".to_owned());
        };
        self.cancel_trial_task();
        self.cancel_settle_task();
        let _ = self.sentinel.write_applying(id, &theme.current.hash);
        {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            state.suppressed = false;
            state.verifying = true;
            state.allow_rollback = true;
        }
        self.doc.update(|data| {
            data.active_id = Some(id.to_owned());
            data.enabled = true;
        });
        self.publish_installed();
        self.publish_trial();
        self.publish_active_and_look();
        self.publish_custom_css();
        Ok(())
    }

    pub(crate) fn deactivate(&self) {
        self.revert_trial();
        self.cancel_settle_task();
        let _ = self.sentinel.clear_any();
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .verifying = false;
        self.doc.update(|data| data.active_id = None);
        self.publish_installed();
        self.publish_active_and_look();
    }

    pub(crate) fn uninstall(&self, id: &str) {
        let trial_matches = self
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .trial
            .as_ref()
            .is_some_and(|t| t.id == id);
        if trial_matches {
            self.revert_trial();
        }
        let was_active = self.doc.read(|d| d.active_id.as_deref() == Some(id));
        if was_active {
            self.cancel_settle_task();
            let _ = self.sentinel.clear_any();
            self.state
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .verifying = false;
        }
        self.doc.update(|data| {
            data.installed.remove(id);
            if data.active_id.as_deref() == Some(id) {
                data.active_id = None;
            }
        });
        self.collect_garbage(true);
        self.publish_installed();
        self.publish_active_and_look();
    }

    pub(crate) fn rollback(&self, id: &str, pinned: bool) {
        let Some(theme) = self.doc.read(|d| d.installed.get(id).cloned()) else {
            return;
        };
        let Some(previous) = theme.previous.clone() else {
            return;
        };
        let next = rolled_back(&theme, &previous, pinned);
        let hash = next.current.hash.clone();
        self.doc.update(|data| {
            data.installed.insert(id.to_owned(), next);
        });
        let is_active = self
            .doc
            .read(|d| d.active_id.as_deref() == Some(id) && d.enabled);
        if is_active {
            let _ = self.sentinel.write_applying(id, &hash);
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            state.verifying = true;
            state.allow_rollback = false;
        }
        self.collect_garbage(false);
        self.publish_installed();
        self.publish_active_and_look();
    }

    pub(crate) fn set_enabled(&self, enabled: bool) {
        if !enabled {
            self.revert_trial();
            self.cancel_settle_task();
            let _ = self.sentinel.clear_any();
            self.state
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .verifying = false;
            self.doc.update(|data| data.enabled = false);
            self.publish_installed();
            self.publish_active_and_look();
            return;
        }
        let persisted = self.doc.get();
        if let Some(id) = persisted.active_id.as_deref()
            && let Some(theme) = persisted.installed.get(id)
            && !is_broken(theme, &theme.current.hash, &self.app_version)
        {
            let _ = self.sentinel.write_applying(id, &theme.current.hash);
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            state.suppressed = false;
            state.verifying = true;
            state.allow_rollback = true;
        }
        self.doc.update(|data| data.enabled = true);
        self.publish_installed();
        self.publish_active_and_look();
        self.publish_custom_css();
    }

    pub(crate) fn set_pinned(&self, id: &str, pinned: bool) {
        self.doc.update(|data| {
            if let Some(theme) = data.installed.get_mut(id) {
                theme.pinned = pinned;
            }
        });
        self.publish_installed();
    }

    pub(crate) fn set_auto_update(&self, auto_update: bool) {
        self.doc.update(|data| data.auto_update = auto_update);
        self.publish_installed();
    }

    pub(crate) fn report_alive(&self, alive: bool) {
        self.sentinel.report_alive(alive, self.clock.now_mono_ms());
    }

    pub(crate) fn mark_reload(&self) -> bool {
        self.sentinel.mark_reload().unwrap_or(false)
    }
}
