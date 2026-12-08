use std::path::Path;
use std::sync::PoisonError;
use std::time::SystemTime;

use sc_i18n::{Lang, text, text_with};
use sc_store::{Doc, Error as StoreError, Migrations, Store};

use crate::legacy;
use crate::manager::ThemesManager;
use crate::records::{PersistedThemes, active_theme};
use crate::sentinel::crashed_theme;
use crate::slices::{ThemeErrorSlice, ThemeNotice, ThemeNoticeAction, ThemeNoticeKind};

const DOC_NAME: &str = "themes";
const DOC_VERSION: u32 = 1;
const LEGACY_FILE: &str = "sc-themes.json";

pub(crate) fn open_doc(store: &Store, data_dir: &Path) -> Result<Doc<PersistedThemes>, StoreError> {
    let doc_path = store.root().join(format!("{DOC_NAME}.json"));
    let existed = doc_path.exists();
    let doc = store.doc_with::<PersistedThemes>(DOC_NAME, Migrations::new(DOC_VERSION))?;
    if !existed && let Some(imported) = legacy::import_v1(&data_dir.join(LEGACY_FILE)) {
        doc.set(imported);
    }
    Ok(doc)
}

impl ThemesManager {
    pub(crate) fn boot(&self, safe_mode_flag: bool) {
        if safe_mode_flag {
            self.safe_mode_off(false);
        }
        let prev_sentinel = self.sentinel.read();
        if prev_sentinel.is_some() {
            let _ = self.sentinel.clear_any();
        }
        let persisted = self.doc.get();
        if let Some((id, theme)) = active_theme(&persisted, &self.app_version) {
            if crashed_theme(
                prev_sentinel.as_ref(),
                Some(id),
                Some(theme.current.hash.as_str()),
            ) {
                let id_owned = id.to_owned();
                let name = theme.current.name.clone();
                self.doc.update(|data| data.enabled = false);
                self.emit_notice(
                    ThemeNoticeKind::CrashOff,
                    Some(id_owned),
                    Some(name),
                    Some(ThemeNoticeAction::Enable),
                    &[],
                );
            } else {
                let _ = self.sentinel.write_applying(id, &theme.current.hash);
                let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
                state.verifying = true;
                state.allow_rollback = true;
            }
        }
        self.publish_all();
    }

    pub(crate) fn lang(&self) -> Lang {
        Lang::parse(self.settings.read(|s| s.language).code())
    }

    pub(crate) fn text(&self, key: &str, args: &[(&str, &str)]) -> String {
        let lang = self.lang();
        if args.is_empty() {
            text(lang, key)
        } else {
            text_with(lang, key, args)
        }
    }

    pub(crate) fn emit_notice(
        &self,
        kind: ThemeNoticeKind,
        theme_id: Option<String>,
        theme_name: Option<String>,
        action: Option<ThemeNoticeAction>,
        extra_args: &[(&str, &str)],
    ) {
        let mut args: Vec<(&str, &str)> = extra_args.to_vec();
        if let Some(name) = theme_name.as_deref() {
            args.push(("name", name));
        }
        let i18n_key = kind.i18n_key().to_owned();
        let message = self.text(&i18n_key, &args);
        let notice = ThemeNotice {
            kind,
            theme_id,
            theme_name,
            i18n_key,
            message,
            action,
        };
        if kind.is_error() {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            state.last_error = Some(notice.clone());
            self.slices.error.set(ThemeErrorSlice {
                last: Some(notice.clone()),
            });
        }
        self.slices.notice.emit(&notice);
    }

    pub(crate) fn emit_mini_player_fallback(
        &self,
        theme_id: String,
        theme_name: String,
        reason: String,
    ) {
        let notice = ThemeNotice {
            kind: ThemeNoticeKind::MiniPlayerFallback,
            theme_id: Some(theme_id),
            theme_name: Some(theme_name),
            i18n_key: ThemeNoticeKind::MiniPlayerFallback.i18n_key().to_owned(),
            message: reason,
            action: None,
        };
        {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            state.last_error = Some(notice.clone());
            self.slices.error.set(ThemeErrorSlice {
                last: Some(notice.clone()),
            });
        }
        self.slices.notice.emit(&notice);
    }

    pub(crate) fn clear_mini_player_error_if_active(&self) {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        if state
            .last_error
            .as_ref()
            .is_some_and(|n| n.kind == ThemeNoticeKind::MiniPlayerFallback)
        {
            state.last_error = None;
            self.slices.error.set(ThemeErrorSlice { last: None });
        }
    }

    pub(crate) fn clear_error(&self) {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        state.last_error = None;
        self.slices.error.set(ThemeErrorSlice { last: None });
    }

    pub(crate) fn collect_garbage(&self, after_remove: bool) {
        let persisted = self.doc.get();
        if !after_remove && persisted.installed.is_empty() {
            return;
        }
        let mut keep = Vec::new();
        for theme in persisted.installed.values() {
            keep.extend(theme.current.file_names());
            if let Some(prev) = &theme.previous {
                keep.extend(prev.file_names());
            }
        }
        if let Some(trial) = self
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .trial
            .as_ref()
        {
            keep.extend(trial.version.file_names());
        }
        let _ = self.files.collect_garbage(&keep, SystemTime::now());
    }
}
