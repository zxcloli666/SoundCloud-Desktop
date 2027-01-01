use std::sync::PoisonError;

use crate::files::InstalledVersion;
use crate::manager::{ActiveTrial, ThemesManager};
use crate::records::{is_broken, with_version};

impl ThemesManager {
    /// Applies a theme for an open-ended trial: it stays active until the user
    /// keeps it (`keep_trial`) or reverts it (`revert_trial`).
    pub(crate) async fn start_trial(&self, id: &str) -> Result<(), String> {
        let existing = self.doc.read(|d| d.installed.get(id).cloned());
        let entry = self
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .catalog
            .as_ref()
            .and_then(|c| c.themes.iter().find(|t| t.id == id).cloned());

        if let Some(theme) = &existing {
            if is_broken(theme, &theme.current.hash, &self.app_version) {
                return Err("theme is marked broken".to_owned());
            }
        } else if !entry.as_ref().is_some_and(|e| e.compatible) {
            return Err("theme is unavailable or incompatible".to_owned());
        }

        self.revert_trial();
        self.set_busy(Some(id.to_owned()))?;
        let version: InstalledVersion = match existing {
            Some(theme) => theme.current,
            None => {
                let entry = entry.unwrap();
                match self
                    .files
                    .download_version(&self.fetcher, &self.raw_base, &entry)
                    .await
                {
                    Ok(version) => version,
                    Err(error) => {
                        self.set_busy(None).ok();
                        self.notify_file_error(&error, id, &entry.name);
                        return Err(error.to_string());
                    }
                }
            }
        };
        self.set_busy(None).ok();

        {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            state.suppressed = false;
            state.trial = Some(ActiveTrial {
                id: id.to_owned(),
                version,
            });
        }
        self.publish_active_and_look();
        self.publish_trial();
        self.publish_custom_css();
        Ok(())
    }

    pub(crate) fn keep_trial(&self) {
        let trial = self
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .trial
            .take();
        let Some(trial) = trial else {
            return;
        };
        let (id, version) = (trial.id, trial.version);
        let hash = version.hash.clone();
        let now = self.clock.now_unix_ms();
        self.doc.update(|data| {
            data.active_id = Some(id.clone());
            data.enabled = true;
            if !data.installed.contains_key(&id) {
                data.installed
                    .insert(id.clone(), with_version(version, None, now));
            }
        });
        let _ = self.sentinel.write_applying(&id, &hash);
        {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            state.verifying = true;
            state.allow_rollback = true;
        }
        self.collect_garbage(false);
        self.publish_installed();
        self.publish_active_and_look();
        self.publish_trial();
    }

    pub(crate) fn revert_trial(&self) {
        let had_trial = self
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .trial
            .take()
            .is_some();
        if !had_trial {
            return;
        }
        self.collect_garbage(true);
        self.publish_active_and_look();
        self.publish_trial();
    }
}
