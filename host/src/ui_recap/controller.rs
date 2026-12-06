use std::sync::{Arc, Mutex, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

use sc_app::{App, Slice};
use sc_library::{
    Library, ListKey, RecapSummary, Stats, StatsPeriod, build_recap, recap_window_year,
};
use serde_json::Value;

use super::types::RecapView;
use crate::ui_collection::helpers::set_if_changed;
use crate::ui_library::layout::read_list;

#[derive(Default)]
struct State {
    mounted: bool,
    index: usize,
    held: bool,
    share_copied: bool,
}

#[derive(Clone)]
pub(crate) struct RecapController {
    state: Arc<Mutex<State>>,
    slice: Arc<Mutex<Option<Slice<RecapView>>>>,
}

impl RecapController {
    pub(crate) fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(State::default())),
            slice: Arc::new(Mutex::new(None)),
        }
    }

    pub(crate) fn attach(&self, slice: Slice<RecapView>) {
        *self.slice.lock().unwrap_or_else(PoisonError::into_inner) = Some(slice);
    }

    pub(crate) fn is_mounted(&self) -> bool {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .mounted
    }

    pub(crate) fn set_mounted(&self, app: &App, mounted: bool) {
        let changed = {
            let mut g = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            if g.mounted == mounted {
                return;
            }
            g.mounted = mounted;
            if mounted {
                g.index = 0;
                g.held = false;
                g.share_copied = false;
            }
            true
        };
        if !changed {
            return;
        }
        let key = stats_key();
        let library = app.state::<Library>();
        if mounted {
            library.open(key);
            self.sync(app);
        } else {
            library.close(&key);
        }
    }

    pub(crate) fn step(&self, app: &App, delta: i32) {
        let count = self.slide_count(app);
        if count == 0 {
            return;
        }
        {
            let mut g = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            let next = if delta > 0 {
                g.index.saturating_add(delta as usize).min(count - 1)
            } else {
                g.index.saturating_sub(delta.unsigned_abs() as usize)
            };
            if g.index == next {
                return;
            }
            g.index = next;
        }
        self.sync(app);
    }

    pub(crate) fn goto(&self, app: &App, index: usize) {
        let count = self.slide_count(app);
        if count == 0 {
            return;
        }
        let clamped = index.min(count - 1);
        {
            let mut g = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            if g.index == clamped {
                return;
            }
            g.index = clamped;
        }
        self.sync(app);
    }

    pub(crate) fn restart(&self, app: &App) {
        {
            let mut g = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            g.index = 0;
            g.held = false;
            g.share_copied = false;
        }
        self.sync(app);
    }

    pub(crate) fn set_held(&self, app: &App, held: bool) {
        {
            let mut g = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            if g.held == held {
                return;
            }
            g.held = held;
        }
        self.sync(app);
    }

    pub(crate) fn set_share_copied(&self, app: &App, copied: bool) {
        {
            let mut g = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            if g.share_copied == copied {
                return;
            }
            g.share_copied = copied;
        }
        self.sync(app);
    }

    pub(crate) fn retry(&self, app: &App) {
        app.state::<Library>().refresh(&stats_key());
        self.sync(app);
    }

    fn slide_count(&self, app: &App) -> usize {
        read_summary(app, current_recap_year())
            .map(|s| s.slides.len())
            .unwrap_or(0)
    }

    pub(crate) fn sync(&self, app: &App) {
        let slice = self.slice.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(slice) = slice.as_ref() else {
            return;
        };
        let g = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        if !g.mounted {
            return;
        }
        let logged_in = app
            .store()
            .get(sc_auth::SLICE_KEY)
            .and_then(|s| s.value.get("loggedIn").and_then(Value::as_bool))
            .unwrap_or(true);
        let year = current_recap_year();
        let key = stats_key();
        let present = app.store().get(&key.family_key()).is_some();
        let list = read_list(app.store(), &key);
        let summary = read_summary(app, year);
        let ready = summary.as_ref().is_some_and(|s| s.ready);
        let slides = summary
            .as_ref()
            .map(|s| s.slides.clone())
            .unwrap_or_default();
        let clamped = if slides.is_empty() {
            0
        } else {
            g.index.min(slides.len() - 1)
        };
        let share_text = summary.as_ref().map(format_share_text).unwrap_or_default();
        let view = RecapView {
            loading: (list.loading || !present) && summary.is_none() && list.error.is_none(),
            error: list.error.is_some() && summary.is_none(),
            logged_in,
            ready,
            year,
            next_year: year + 1,
            index: clamped,
            held: g.held,
            slides,
            summary,
            share_copied: g.share_copied,
            share_text,
        };
        set_if_changed(slice, view);
    }
}

fn stats_key() -> ListKey {
    ListKey::Stats {
        period: StatsPeriod::Year,
        offset: 0,
    }
}

fn read_summary(app: &App, year: i32) -> Option<RecapSummary> {
    let list = read_list(app.store(), &stats_key());
    let raw = list.page.as_ref()?.get("stats")?.clone();
    let stats: Stats = serde_json::from_value(raw).ok()?;
    Some(build_recap(&stats, year))
}

fn format_share_text(summary: &RecapSummary) -> String {
    let mut lines = vec![
        format!("SoundCloud Desktop {} Recap", summary.year),
        format!("{} min · {} plays", summary.minutes, summary.plays),
    ];
    if let Some(artist) = &summary.top_artist {
        lines.push(format!("Top artist: {}", artist.artist_name));
    }
    if let Some(track) = summary.top_tracks.first() {
        lines.push(format!(
            "Top track: {} - {}",
            track.artist_name, track.title
        ));
    }
    lines.join("\n")
}

fn current_recap_year() -> i32 {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(1_796_000_000);
    let (year, month, day) = civil_from_days(secs.div_euclid(86_400));
    recap_window_year(year, month, day).unwrap_or(year)
}

fn civil_from_days(days: i64) -> (i32, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    ((y + i64::from(m <= 2)) as i32, m as u32, d as u32)
}
