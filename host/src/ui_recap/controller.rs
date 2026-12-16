use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use sc_app::{App, Slice};
use sc_recap::RecapHandle;

use super::types::{
    RecapCardAspect, RecapCardTemplate, RecapExplorerTab, RecapMode, RecapQuizKind, RecapQuizState,
    RecapView,
};
use super::view::{read_recap_state, sync_locked};

#[derive(Default)]
pub(super) struct State {
    pub(super) slice: Option<Slice<RecapView>>,
    pub(super) mounted: bool,
    pub(super) mode: RecapMode,
    pub(super) explorer_tab: RecapExplorerTab,
    pub(super) index: usize,
    pub(super) held: bool,
    pub(super) muted: bool,
    pub(super) quiz: RecapQuizState,
    pub(super) card_template: RecapCardTemplate,
    pub(super) card_aspect: RecapCardAspect,
    pub(super) share_copied: bool,
    pub(super) share_saved: bool,
}

#[derive(Clone)]
pub(crate) struct RecapController {
    state: Arc<Mutex<State>>,
}

impl RecapController {
    pub(crate) fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(State::default())),
        }
    }

    pub(crate) fn attach(&self, slice: Slice<RecapView>) {
        self.lock().slice = Some(slice);
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn set_mounted(&self, app: &App, mounted: bool, year: Option<i32>) {
        let should_load = {
            let mut g = self.lock();
            if g.mounted == mounted && (!mounted || year.is_none()) {
                return;
            }
            g.mounted = mounted;
            if mounted {
                g.index = 0;
                g.held = false;
                g.share_copied = false;
                g.share_saved = false;
                sync_locked(&g, app);
                true
            } else {
                g.held = false;
                false
            }
        };

        if should_load {
            spawn_load(app, year, false);
        }
    }

    pub(crate) fn set_mode(&self, app: &App, mode: RecapMode) {
        let mut g = self.lock();
        if g.mode == mode {
            return;
        }
        g.mode = mode;
        if mode != RecapMode::Story {
            g.held = false;
        }
        sync_locked(&g, app);
    }

    pub(crate) fn set_explorer_tab(&self, app: &App, tab: RecapExplorerTab) {
        let mut g = self.lock();
        if g.explorer_tab == tab {
            return;
        }
        g.explorer_tab = tab;
        sync_locked(&g, app);
    }

    pub(crate) fn select_year(&self, app: &App, year: i32) {
        {
            let mut g = self.lock();
            g.index = 0;
            g.held = false;
            g.quiz = RecapQuizState::default();
            g.share_copied = false;
            g.share_saved = false;
            sync_locked(&g, app);
        }
        spawn_load(app, Some(year), false);
    }

    pub(crate) fn step(&self, app: &App, delta: i32) {
        let count = read_recap_state(app).acts.len();
        if count == 0 {
            return;
        }
        let mut g = self.lock();
        let next = if delta > 0 {
            g.index.saturating_add(delta as usize).min(count - 1)
        } else {
            g.index.saturating_sub(delta.unsigned_abs() as usize)
        };
        if g.index == next {
            return;
        }
        g.index = next;
        sync_locked(&g, app);
    }

    pub(crate) fn goto(&self, app: &App, index: usize) {
        let count = read_recap_state(app).acts.len();
        if count == 0 {
            return;
        }
        let clamped = index.min(count - 1);
        let mut g = self.lock();
        if g.index == clamped {
            return;
        }
        g.index = clamped;
        sync_locked(&g, app);
    }

    pub(crate) fn restart(&self, app: &App) {
        let mut g = self.lock();
        g.mode = RecapMode::Story;
        g.index = 0;
        g.held = false;
        g.quiz = RecapQuizState::default();
        g.share_copied = false;
        g.share_saved = false;
        sync_locked(&g, app);
    }

    pub(crate) fn set_held(&self, app: &App, held: bool) {
        let mut g = self.lock();
        if g.held == held {
            return;
        }
        g.held = held;
        sync_locked(&g, app);
    }

    pub(crate) fn set_muted(&self, app: &App, muted: bool) {
        let mut g = self.lock();
        if g.muted == muted {
            return;
        }
        g.muted = muted;
        sync_locked(&g, app);
    }

    pub(crate) fn quiz_pick(&self, app: &App, kind: RecapQuizKind, choice: String) {
        let mut g = self.lock();
        match kind {
            RecapQuizKind::Track => {
                if g.quiz.track_pick.is_some() {
                    return;
                }
                g.quiz.track_pick = Some(choice);
            }
            RecapQuizKind::Artist => {
                if g.quiz.artist_pick.is_some() {
                    return;
                }
                g.quiz.artist_pick = Some(choice);
            }
        }
        sync_locked(&g, app);
    }

    pub(crate) fn set_studio(
        &self,
        app: &App,
        template: Option<RecapCardTemplate>,
        aspect: Option<RecapCardAspect>,
    ) {
        let mut g = self.lock();
        let mut changed = false;
        if let Some(t) = template
            && g.card_template != t
        {
            g.card_template = t;
            changed = true;
        }
        if let Some(a) = aspect
            && g.card_aspect != a
        {
            g.card_aspect = a;
            changed = true;
        }
        if changed {
            g.share_copied = false;
            g.share_saved = false;
            sync_locked(&g, app);
        }
    }

    pub(crate) fn set_share_copied(&self, app: &App, copied: bool) {
        let mut g = self.lock();
        if g.share_copied == copied {
            return;
        }
        g.share_copied = copied;
        sync_locked(&g, app);
    }

    pub(crate) fn set_share_saved(&self, app: &App, saved: bool) {
        let mut g = self.lock();
        if g.share_saved == saved {
            return;
        }
        g.share_saved = saved;
        sync_locked(&g, app);
    }

    pub(crate) fn retry(&self, app: &App) {
        let selected = read_recap_state(app).selected_year;
        spawn_load(app, selected, true);
    }

    pub(crate) fn sync(&self, app: &App) {
        sync_locked(&self.lock(), app);
    }
}

fn spawn_load(app: &App, year: Option<i32>, force: bool) {
    let app_clone = app.clone();
    let handle = app.state::<RecapHandle>().clone();
    app.runtime().spawn(async move {
        let _ = handle.load(&app_clone, year, force).await;
    });
}
