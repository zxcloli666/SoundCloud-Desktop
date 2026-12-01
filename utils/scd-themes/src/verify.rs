use std::sync::{Arc, PoisonError};

use crate::manager::ThemesManager;
use crate::probe::{ProbeReport, ProbeVerdict, evaluate_probe};
use crate::records::{active_theme, broken_key, rollback_target};
use crate::slices::ThemeNoticeKind;

impl ThemesManager {
    pub(crate) fn submit_probe(self: &Arc<Self>, report: &ProbeReport) -> ProbeVerdict {
        let failed = evaluate_probe(report);
        if !failed.is_empty() {
            return self.handle_probe_failure(failed);
        }
        let persisted = self.doc.get();
        let active = active_theme(&persisted, &self.app_version)
            .map(|(id, theme)| (id.to_owned(), theme.current.hash.clone()));
        let (in_trial, verifying) = {
            let state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            (state.trial.is_some(), state.verifying)
        };
        if !in_trial
            && verifying
            && let Some((id, hash)) = active
        {
            self.arm_settle(id, hash);
        }
        ProbeVerdict {
            ok: true,
            failed: Vec::new(),
            reverted: false,
        }
    }

    fn handle_probe_failure(&self, failed: Vec<String>) -> ProbeVerdict {
        let trial_info = self
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .trial
            .as_ref()
            .map(|t| (t.id.clone(), t.version.hash.clone(), t.version.name.clone()));
        if let Some((id, hash, name)) = trial_info {
            tracing::warn!(%id, checks = ?failed, "trial theme failed layout probe");
            self.revert_trial();
            self.mark_broken(&id, Some(&hash));
            self.emit_notice(ThemeNoticeKind::BreaksUi, Some(id), Some(name), None, &[]);
            return ProbeVerdict {
                ok: false,
                failed,
                reverted: true,
            };
        }
        let persisted = self.doc.get();
        let Some((id, theme)) = active_theme(&persisted, &self.app_version) else {
            return ProbeVerdict {
                ok: false,
                failed,
                reverted: false,
            };
        };
        let id = id.to_owned();
        let name = theme.current.name.clone();
        tracing::warn!(%id, checks = ?failed, "active theme failed layout probe");
        self.cancel_settle_task();
        self.mark_broken(&id, None);
        self.emit_notice(
            ThemeNoticeKind::BreaksUi,
            Some(id.clone()),
            Some(name),
            None,
            &[],
        );

        let (allow_rollback, catalog) = {
            let state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            (state.allow_rollback, state.catalog.clone())
        };
        let updated = self.doc.read(|d| d.installed.get(&id).cloned());
        if allow_rollback
            && let Some(theme) = updated
            && rollback_target(&theme, catalog.as_ref(), &id, &self.app_version).is_some()
        {
            self.rollback(&id, true);
            return ProbeVerdict {
                ok: false,
                failed,
                reverted: true,
            };
        }
        self.doc.update(|data| data.enabled = false);
        let _ = self.sentinel.clear_any();
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .verifying = false;
        self.publish_installed();
        self.publish_active_and_look();
        ProbeVerdict {
            ok: false,
            failed,
            reverted: true,
        }
    }

    fn arm_settle(self: &Arc<Self>, id: String, hash: String) {
        let epoch = {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            if let Some(task) = state.settle_task.take() {
                task.abort();
            }
            state.settle_gen = state.settle_gen.wrapping_add(1);
            state.settle_gen
        };
        let weak = Arc::downgrade(self);
        let sleep_fut = self.clock.sleep(self.sentinel_settle);
        let handle = self
            .runtime
            .spawn(async move {
                sleep_fut.await;
                let Some(manager) = weak.upgrade() else {
                    return;
                };
                let matches = {
                    let mut state = manager.state.lock().unwrap_or_else(PoisonError::into_inner);
                    if state.settle_gen == epoch {
                        state.verifying = false;
                        state.settle_task = None;
                        true
                    } else {
                        false
                    }
                };
                if matches {
                    if manager.sentinel.holds(&id, &hash) {
                        let _ = manager.sentinel.clear_own();
                    }
                    manager.publish_active_and_look();
                }
            })
            .abort_handle();
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        if state.settle_gen == epoch {
            state.settle_task = Some(handle);
        } else {
            handle.abort();
        }
    }

    pub(crate) fn mark_broken(&self, id: &str, hash: Option<&str>) {
        let key_hash = hash.map(str::to_owned);
        let version = self.app_version.clone();
        self.doc.update(|data| {
            if let Some(theme) = data.installed.get_mut(id) {
                let target = key_hash.as_deref().unwrap_or(&theme.current.hash);
                theme.broken_for = Some(broken_key(target, &version));
            }
        });
        self.publish_installed();
    }
}
