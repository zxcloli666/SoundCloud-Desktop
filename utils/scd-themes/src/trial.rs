use std::sync::{Arc, PoisonError};
use std::time::Duration;

use crate::files::InstalledVersion;
use crate::manager::{ActiveTrial, ThemesManager};
use crate::records::{is_broken, with_version};

impl ThemesManager {
    pub(crate) async fn start_trial(self: &Arc<Self>, id: &str) -> Result<(), String> {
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

        let total = self.trial_secs.max(1);
        let until_ms = self.clock.now_unix_ms() + u64::from(total) * 1000;
        let epoch = {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            let next_epoch = state.trial.as_ref().map_or(1, |t| t.epoch.wrapping_add(1));
            state.suppressed = false;
            state.trial = Some(ActiveTrial {
                id: id.to_owned(),
                version,
                until_ms,
                remaining_secs: total,
                total_secs: total,
                epoch: next_epoch,
                task: None,
            });
            next_epoch
        };

        let weak = Arc::downgrade(self);
        let clock = Arc::clone(&self.clock);
        let first_tick = clock.sleep(Duration::from_secs(1));
        let handle = self
            .runtime
            .spawn(async move {
                let mut next_tick = first_tick;
                for left in (0..total).rev() {
                    next_tick.await;
                    let Some(manager) = weak.upgrade() else {
                        return;
                    };
                    let still_active = {
                        let mut state =
                            manager.state.lock().unwrap_or_else(PoisonError::into_inner);
                        match state.trial.as_mut() {
                            Some(trial) if trial.epoch == epoch => {
                                trial.remaining_secs = left;
                                true
                            }
                            _ => false,
                        }
                    };
                    if !still_active {
                        return;
                    }
                    if left == 0 {
                        manager.revert_trial();
                        return;
                    }
                    next_tick = clock.sleep(Duration::from_secs(1));
                    manager.publish_trial();
                }
            })
            .abort_handle();

        {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            if let Some(trial) = state.trial.as_mut()
                && trial.epoch == epoch
            {
                trial.task = Some(handle);
            } else {
                handle.abort();
            }
        }
        self.publish_active_and_look();
        self.publish_trial();
        self.publish_custom_css();
        Ok(())
    }

    pub(crate) fn keep_trial(&self) {
        let trial = {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            let Some(trial) = state.trial.take() else {
                return;
            };
            if let Some(task) = trial.task {
                task.abort();
            }
            (trial.id, trial.version)
        };
        let (id, version) = trial;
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
        let had_trial = {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            match state.trial.take() {
                Some(trial) => {
                    if let Some(task) = trial.task {
                        task.abort();
                    }
                    true
                }
                None => false,
            }
        };
        if !had_trial {
            return;
        }
        self.collect_garbage(true);
        self.publish_active_and_look();
        self.publish_trial();
    }
}
