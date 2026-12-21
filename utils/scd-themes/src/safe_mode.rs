use std::sync::PoisonError;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::look::ResolvedScheme;
use crate::manager::ThemesManager;
use crate::records::active_theme;
use crate::slices::ThemeNoticeKind;

pub(crate) struct SafeOffSnapshot {
    pub custom: bool,
    pub theme: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct PanicResult {
    pub safe_mode: bool,
    pub changed: bool,
}

impl ThemesManager {
    pub(crate) fn safe_mode_off(&self, relaunch: bool) {
        let desktop = self.desktop.get();
        let custom_on = desktop.custom_css_enabled && !desktop.custom_css.trim().is_empty();
        let theme_on = {
            let persisted = self.doc.get();
            let state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            state.trial.is_some() || active_theme(&persisted, &self.app_version).is_some()
        };
        self.cancel_trial_task();
        self.cancel_settle_task();
        self.desktop.set_custom_css_enabled(false);
        self.doc.update(|data| data.enabled = false);
        let _ = self.sentinel.clear_any();
        {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            state.suppressed = true;
            state.verifying = false;
            if custom_on || theme_on {
                state.last_safe_off = Some(SafeOffSnapshot {
                    custom: custom_on,
                    theme: theme_on,
                });
            }
        }
        tracing::info!(relaunch, custom_on, theme_on, "safe mode turned styles off");
        self.publish_installed();
        self.publish_active_and_look();
        self.publish_trial();
        self.publish_custom_css();
        if relaunch {
            self.emit_notice(ThemeNoticeKind::SafeModeRelaunch, None, None, None, &[]);
        }
    }

    pub(crate) fn panic_toggle(&self) -> PanicResult {
        let desktop = self.desktop.get();
        let custom_on = desktop.custom_css_enabled && !desktop.custom_css.trim().is_empty();
        let (suppressed, trial_on) = {
            let state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            (state.suppressed, state.trial.is_some())
        };
        let theme_on = trial_on || active_theme(&self.doc.get(), &self.app_version).is_some();

        if (!suppressed && custom_on) || (!suppressed && theme_on) {
            self.safe_mode_off(false);
            self.emit_notice(ThemeNoticeKind::SafeModeOff, None, None, None, &[]);
            return PanicResult {
                safe_mode: true,
                changed: true,
            };
        }

        let restore = {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            let persisted = self.doc.get();
            let fallback = SafeOffSnapshot {
                custom: !desktop.custom_css.trim().is_empty(),
                theme: persisted
                    .active_id
                    .as_deref()
                    .is_some_and(|id| persisted.installed.contains_key(id)),
            };
            state.last_safe_off.take().unwrap_or(fallback)
        };
        if !restore.custom && !restore.theme {
            return PanicResult {
                safe_mode: false,
                changed: false,
            };
        }
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .suppressed = false;
        if restore.custom {
            self.desktop.set_custom_css_enabled(true);
        }
        if restore.theme {
            self.set_enabled(true);
        } else {
            self.publish_custom_css();
            self.publish_active_and_look();
        }
        self.emit_notice(ThemeNoticeKind::SafeModeOn, None, None, None, &[]);
        PanicResult {
            safe_mode: false,
            changed: true,
        }
    }

    pub(crate) fn on_desktop_settings_changed(&self) {
        {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            if self.desktop.read(|s| s.custom_css_enabled) {
                state.suppressed = false;
            }
        }
        self.publish_custom_css();
        self.publish_active_and_look();
    }

    pub(crate) fn set_system_scheme(&self, scheme: ResolvedScheme) {
        let changed = {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            let changed = state.system_scheme != scheme;
            state.system_scheme = scheme;
            changed
        };
        if changed {
            self.publish_active_and_look();
        }
    }

    pub(crate) fn set_cover_accent(&self, accent: Option<String>) {
        let changed = {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            let changed = state.cover_accent != accent;
            state.cover_accent = accent;
            changed
        };
        if changed {
            self.publish_active_and_look();
        }
    }
}
