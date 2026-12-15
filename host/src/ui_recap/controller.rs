use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use sc_app::{App, Slice};
use sc_recap::{RecapData, RecapHandle, RecapState};
use serde_json::Value;

use super::types::{
    RecapCardAspect, RecapCardTemplate, RecapExplorerTab, RecapMode, RecapQuizKind, RecapQuizState,
    RecapView,
};
use crate::ui_collection::helpers::set_if_changed;

#[derive(Default)]
struct State {
    slice: Option<Slice<RecapView>>,
    mounted: bool,
    mode: RecapMode,
    explorer_tab: RecapExplorerTab,
    index: usize,
    held: bool,
    muted: bool,
    quiz: RecapQuizState,
    card_template: RecapCardTemplate,
    card_aspect: RecapCardAspect,
    share_copied: bool,
    share_saved: bool,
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
            let app_clone = app.clone();
            let handle = app.state::<RecapHandle>().clone();
            app.runtime().spawn(async move {
                let _ = handle.load(&app_clone, year, false).await;
            });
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
        let app_clone = app.clone();
        let handle = app.state::<RecapHandle>().clone();
        app.runtime().spawn(async move {
            let _ = handle.load(&app_clone, Some(year), false).await;
        });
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
        let app_clone = app.clone();
        let handle = app.state::<RecapHandle>().clone();
        app.runtime().spawn(async move {
            let _ = handle.load(&app_clone, selected, true).await;
        });
    }

    pub(crate) fn sync(&self, app: &App) {
        sync_locked(&self.lock(), app);
    }
}

fn sync_locked(g: &State, app: &App) {
    let Some(slice) = g.slice.as_ref() else {
        return;
    };
    if !g.mounted {
        return;
    }
    let logged_in = app
        .store()
        .get(sc_auth::SLICE_KEY)
        .and_then(|s| s.value.get("loggedIn").and_then(Value::as_bool))
        .unwrap_or(true);
    let state = read_recap_state(app);
    let clamped = if state.acts.is_empty() {
        0
    } else {
        g.index.min(state.acts.len() - 1)
    };
    let share_text = state
        .data
        .as_ref()
        .map(format_share_text)
        .unwrap_or_default();

    let view = RecapView {
        status: state.status,
        logged_in,
        window: state.window,
        window_year: state.window_year,
        selected_year: state.selected_year,
        available_years: state.available_years,
        mode: g.mode,
        explorer_tab: g.explorer_tab,
        acts: state.acts,
        index: clamped,
        held: g.held,
        muted: g.muted,
        quiz: g.quiz.clone(),
        card_template: g.card_template,
        card_aspect: g.card_aspect,
        share_copied: g.share_copied,
        share_saved: g.share_saved,
        share_text,
        data: state.data,
        error: state.error,
    };
    set_if_changed(slice, view);
}

fn read_recap_state(app: &App) -> RecapState {
    app.store()
        .get(sc_recap::SLICE_KEY)
        .and_then(|s| serde_json::from_value::<RecapState>((*s.value).clone()).ok())
        .unwrap_or_default()
}

fn format_share_text(data: &RecapData) -> String {
    let mut lines = vec![
        format!(
            "SoundCloud Desktop {} Recap [{}]",
            data.year, data.archetype.dna_code
        ),
        format!(
            "{} min · {} plays · {} artists",
            data.totals.minutes, data.totals.plays, data.totals.unique_artists
        ),
    ];
    if let Some(pct) = data.totals.top_listener_pct {
        lines.push(format!(
            "Top {}% of SoundCloud Desktop listeners",
            format_pct(pct)
        ));
    }
    if let Some(artist) = data.top_artists.first() {
        let mut line = format!("Top artist: {}", artist.name);
        if let Some(pct) = artist.top_listener_pct {
            line.push_str(&format!(" (Top {}%)", format_pct(pct)));
        }
        lines.push(line);
    }
    if let Some(track) = data.top_tracks.first() {
        let mut line = format!("Top track: {} - {}", track.artist_name, track.title);
        if let Some(pct) = track.top_listener_pct {
            line.push_str(&format!(" (Top {}%)", format_pct(pct)));
        }
        lines.push(line);
    }
    lines.join("\n")
}

fn format_pct(pct: f32) -> String {
    if !pct.is_finite() || pct <= 0.0 {
        return "0.001".to_owned();
    }
    let raw = if pct < 0.01 {
        format!("{pct:.3}")
    } else if pct < 0.1 {
        format!("{pct:.2}")
    } else if pct < 1.0 {
        format!("{pct:.1}")
    } else {
        return format!("{}", pct.round() as u32);
    };
    raw.trim_end_matches('0').trim_end_matches('.').to_owned()
}

#[cfg(test)]
mod tests {
    use super::format_pct;

    #[test]
    fn format_pct_preserves_thousandths_and_hundredths() {
        assert_eq!(format_pct(0.001), "0.001");
        assert_eq!(format_pct(0.002), "0.002");
        assert_eq!(format_pct(0.005), "0.005");
        assert_eq!(format_pct(0.01), "0.01");
        assert_eq!(format_pct(0.05), "0.05");
        assert_eq!(format_pct(0.1), "0.1");
        assert_eq!(format_pct(0.5), "0.5");
        assert_eq!(format_pct(2.0), "2");
        assert_eq!(format_pct(15.0), "15");
    }
}
