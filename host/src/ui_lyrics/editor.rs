use std::sync::{Arc, Mutex, PoisonError};

use sc_app::{App, Slice, Store};
use sc_lyrics::{Lyrics, LyricsPaste};
use serde_json::Value;

use super::editor_types::{
    LyricsEditorBusy, LyricsEditorFailure, LyricsEditorTab, LyricsEditorView,
};
use crate::ui_collection::helpers::set_if_changed;

#[derive(Clone)]
pub(crate) struct LyricsEditorController {
    state: Arc<Mutex<LyricsEditorView>>,
    slice: Arc<Mutex<Option<Slice<LyricsEditorView>>>>,
}

impl LyricsEditorController {
    pub(crate) fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(LyricsEditorView::default())),
            slice: Arc::new(Mutex::new(None)),
        }
    }

    pub(crate) fn attach(&self, slice: Slice<LyricsEditorView>) {
        *self.slice.lock().unwrap_or_else(PoisonError::into_inner) = Some(slice);
    }

    pub(crate) fn republish(&self, app: &App) {
        if !app.drawing() {
            return;
        }
        let view = self.lock().clone();
        self.push_view(app, view);
    }

    pub(crate) fn open(
        &self,
        app: &App,
        urn: String,
        tab: Option<LyricsEditorTab>,
    ) -> LyricsEditorView {
        let resolved = tab.unwrap_or_else(|| default_tab_for(app.store(), &urn));
        let (view, open_find) = {
            let mut g = self.lock();
            g.urn = Some(urn.clone());
            g.tab = Some(resolved);
            g.failed = None;
            (g.clone(), resolved == LyricsEditorTab::Find)
        };
        let lyrics = app.state::<Lyrics>();
        if open_find {
            lyrics.find_open(&urn);
        } else {
            lyrics.find_close();
        }
        self.push_view(app, view.clone());
        view
    }

    pub(crate) fn set_tab(&self, app: &App, urn: String, tab: LyricsEditorTab) -> LyricsEditorView {
        let view = {
            let mut g = self.lock();
            g.urn = Some(urn.clone());
            g.tab = Some(tab);
            g.failed = None;
            g.clone()
        };
        let lyrics = app.state::<Lyrics>();
        if tab == LyricsEditorTab::Find {
            lyrics.find_open(&urn);
        } else {
            lyrics.find_close();
        }
        self.push_view(app, view.clone());
        view
    }

    pub(crate) fn close(&self, app: &App) -> LyricsEditorView {
        let (view, was_find) = {
            let mut g = self.lock();
            let was_find = g.tab == Some(LyricsEditorTab::Find);
            g.tab = None;
            g.failed = None;
            if g.busy == LyricsEditorBusy::Idle {
                g.urn = None;
            }
            (g.clone(), was_find)
        };
        self.push_view(app, view.clone());
        if was_find {
            app.state::<Lyrics>().find_close();
        }
        view
    }

    pub(crate) fn close_if_open(&self, app: &App) -> bool {
        let is_open = self.lock().tab.is_some();
        if !is_open {
            return false;
        }
        self.close(app);
        true
    }

    pub(crate) fn close_for_urn(&self, app: &App, urn: &str) {
        let matches = {
            let g = self.lock();
            g.tab.is_some() && g.urn.as_deref() == Some(urn)
        };
        if matches {
            self.close(app);
        }
    }

    pub(crate) async fn reset(&self, app: &App, urn: String) -> LyricsEditorView {
        let started = {
            let mut g = self.lock();
            if g.busy != LyricsEditorBusy::Idle {
                return g.clone();
            }
            g.urn = Some(urn.clone());
            g.busy = LyricsEditorBusy::Reset;
            g.failed = None;
            g.clone()
        };
        self.push_view(app, started);

        let result = app.state::<Lyrics>().remove_own(&urn).await;
        let next = {
            let mut g = self.lock();
            g.busy = LyricsEditorBusy::Idle;
            g.failed = result.is_err().then_some(LyricsEditorFailure::Reset);
            if g.tab.is_none() && g.failed.is_none() {
                g.urn = None;
            }
            g.clone()
        };
        self.push_view(app, next.clone());
        next
    }

    pub(crate) async fn paste(&self, app: &App, urn: String, text: String) -> LyricsEditorView {
        let started = {
            let mut g = self.lock();
            if g.busy != LyricsEditorBusy::Idle {
                return g.clone();
            }
            g.urn = Some(urn.clone());
            g.busy = LyricsEditorBusy::Paste;
            g.failed = None;
            g.clone()
        };
        self.push_view(app, started);

        let result = app
            .dispatch_args("lyrics.paste", LyricsPaste { urn, text })
            .await;
        let ok = result.is_ok();
        let next = {
            let mut g = self.lock();
            g.busy = LyricsEditorBusy::Idle;
            if ok {
                g.tab = None;
                g.urn = None;
                g.failed = None;
            } else {
                g.failed = Some(LyricsEditorFailure::Paste);
            }
            g.clone()
        };
        self.push_view(app, next.clone());
        if ok {
            app.state::<Lyrics>().find_close();
        }
        next
    }

    pub(crate) async fn apply(&self, app: &App, urn: String, lrclib_id: i64) -> LyricsEditorView {
        let started = {
            let mut g = self.lock();
            if g.busy != LyricsEditorBusy::Idle {
                return g.clone();
            }
            g.urn = Some(urn.clone());
            g.busy = LyricsEditorBusy::Apply { lrclib_id };
            g.failed = None;
            g.clone()
        };
        self.push_view(app, started);

        let already_current = is_pick_current(app.store(), lrclib_id);
        let outcome = app.state::<Lyrics>().find_use(lrclib_id);
        let ok = matches!(outcome, Ok(true)) || (matches!(outcome, Ok(false)) && already_current);
        let next = {
            let mut g = self.lock();
            g.busy = LyricsEditorBusy::Idle;
            if ok {
                g.tab = None;
                g.urn = None;
                g.failed = None;
            } else {
                g.failed = Some(LyricsEditorFailure::Apply);
            }
            g.clone()
        };
        self.push_view(app, next.clone());
        if ok {
            app.state::<Lyrics>().find_close();
        }
        next
    }

    fn push_view(&self, app: &App, view: LyricsEditorView) {
        if !app.drawing() {
            return;
        }
        let guard = self.slice.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(slice) = guard.as_ref() {
            set_if_changed(slice, view);
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, LyricsEditorView> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn default_tab_for(store: &Store, urn: &str) -> LyricsEditorTab {
    let key = format!("{}{urn}", sc_lyrics::FAMILY);
    let edit = store.get(&key).and_then(|s| {
        s.value
            .get("edit")
            .and_then(Value::as_str)
            .map(str::to_owned)
    });
    if edit.as_deref() == Some("paste") {
        LyricsEditorTab::Paste
    } else {
        LyricsEditorTab::Find
    }
}

fn is_pick_current(store: &Store, lrclib_id: i64) -> bool {
    let Some(slice) = store.get(sc_lyrics::FIND_KEY) else {
        return false;
    };
    slice
        .value
        .get("picks")
        .and_then(Value::as_array)
        .is_some_and(|picks| {
            picks.iter().any(|p| {
                p.get("lrclibId").and_then(Value::as_i64) == Some(lrclib_id)
                    && p.get("current").and_then(Value::as_bool) == Some(true)
            })
        })
}
