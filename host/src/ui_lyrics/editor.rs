use std::sync::{Arc, Mutex, PoisonError};

use sc_app::{App, Slice, Store};
use sc_lyrics::{Lyrics, LyricsPaste};
use serde_json::Value;

use super::editor_types::{
    LyricsEditorBusy, LyricsEditorFailure, LyricsEditorTab, LyricsEditorView,
};
use crate::ui_collection::helpers::set_if_changed;

#[derive(Default)]
struct Inner {
    view: LyricsEditorView,
    slice: Option<Slice<LyricsEditorView>>,
}

impl Inner {
    fn push(&self, app: &App) {
        if !app.drawing() {
            return;
        }
        if let Some(slice) = self.slice.as_ref() {
            set_if_changed(slice, self.view.clone());
        }
    }
}

#[derive(Clone)]
pub(crate) struct LyricsEditorController {
    state: Arc<Mutex<Inner>>,
}

impl LyricsEditorController {
    pub(crate) fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(Inner::default())),
        }
    }

    pub(crate) fn attach(&self, slice: Slice<LyricsEditorView>) {
        self.lock().slice = Some(slice);
    }

    pub(crate) fn republish(&self, app: &App) {
        self.lock().push(app);
    }

    pub(crate) fn open(
        &self,
        app: &App,
        urn: String,
        tab: Option<LyricsEditorTab>,
    ) -> LyricsEditorView {
        let resolved = tab.unwrap_or_else(|| default_tab_for(app.store(), &urn));
        self.show(app, urn, resolved)
    }

    pub(crate) fn set_tab(&self, app: &App, urn: String, tab: LyricsEditorTab) -> LyricsEditorView {
        self.show(app, urn, tab)
    }

    fn show(&self, app: &App, urn: String, tab: LyricsEditorTab) -> LyricsEditorView {
        let mut g = self.lock();
        g.view.urn = Some(urn.clone());
        g.view.tab = Some(tab);
        g.view.failed = None;
        let lyrics = app.state::<Lyrics>();
        if tab == LyricsEditorTab::Find {
            lyrics.find_open(&urn);
        } else {
            lyrics.find_close();
        }
        g.push(app);
        g.view.clone()
    }

    pub(crate) fn close(&self, app: &App) -> LyricsEditorView {
        let mut g = self.lock();
        close_locked(&mut g, app)
    }

    pub(crate) fn close_if_open(&self, app: &App) -> bool {
        let mut g = self.lock();
        if g.view.tab.is_none() {
            return false;
        }
        close_locked(&mut g, app);
        true
    }

    pub(crate) fn close_for_urn(&self, app: &App, urn: &str) {
        let mut g = self.lock();
        if g.view.tab.is_some() && g.view.urn.as_deref() == Some(urn) {
            close_locked(&mut g, app);
        }
    }

    pub(crate) async fn reset(&self, app: &App, urn: String) -> LyricsEditorView {
        if let Err(view) = self.begin(app, &urn, LyricsEditorBusy::Reset) {
            return view;
        }
        let result = app.state::<Lyrics>().remove_own(&urn).await;
        let mut g = self.lock();
        g.view.busy = LyricsEditorBusy::Idle;
        g.view.failed = result.is_err().then_some(LyricsEditorFailure::Reset);
        if g.view.tab.is_none() && g.view.failed.is_none() {
            g.view.urn = None;
        }
        g.push(app);
        g.view.clone()
    }

    pub(crate) async fn paste(&self, app: &App, urn: String, text: String) -> LyricsEditorView {
        if let Err(view) = self.begin(app, &urn, LyricsEditorBusy::Paste) {
            return view;
        }
        let result = app
            .dispatch_args("lyrics.paste", LyricsPaste { urn, text })
            .await;
        self.finish(app, result.is_ok(), LyricsEditorFailure::Paste)
    }

    pub(crate) async fn apply(&self, app: &App, urn: String, lrclib_id: i64) -> LyricsEditorView {
        if let Err(view) = self.begin(app, &urn, LyricsEditorBusy::Apply { lrclib_id }) {
            return view;
        }
        let already_current = is_pick_current(app.store(), lrclib_id);
        let outcome = app.state::<Lyrics>().find_use(lrclib_id);
        let ok = matches!(outcome, Ok(true)) || (matches!(outcome, Ok(false)) && already_current);
        self.finish(app, ok, LyricsEditorFailure::Apply)
    }

    fn begin(&self, app: &App, urn: &str, busy: LyricsEditorBusy) -> Result<(), LyricsEditorView> {
        let mut g = self.lock();
        if g.view.busy != LyricsEditorBusy::Idle {
            return Err(g.view.clone());
        }
        g.view.urn = Some(urn.to_owned());
        g.view.busy = busy;
        g.view.failed = None;
        g.push(app);
        Ok(())
    }

    fn finish(&self, app: &App, ok: bool, failure: LyricsEditorFailure) -> LyricsEditorView {
        let mut g = self.lock();
        g.view.busy = LyricsEditorBusy::Idle;
        if ok {
            g.view.tab = None;
            g.view.urn = None;
            g.view.failed = None;
            app.state::<Lyrics>().find_close();
        } else {
            g.view.failed = Some(failure);
        }
        g.push(app);
        g.view.clone()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Inner> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn close_locked(g: &mut Inner, app: &App) -> LyricsEditorView {
    let was_find = g.view.tab == Some(LyricsEditorTab::Find);
    g.view.tab = None;
    g.view.failed = None;
    if g.view.busy == LyricsEditorBusy::Idle {
        g.view.urn = None;
    }
    g.push(app);
    if was_find {
        app.state::<Lyrics>().find_close();
    }
    g.view.clone()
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
                p.get("lrclib_id").and_then(Value::as_i64) == Some(lrclib_id)
                    && p.get("current").and_then(Value::as_bool) == Some(true)
            })
        })
}
