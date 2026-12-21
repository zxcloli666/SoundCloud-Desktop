use std::time::{Duration, Instant};

use sc_app::{Builder, Slice, Store};
use sc_cache::DOWNLOAD_PREFIX;
use sc_player::DECK_KEY;
use serde::Serialize;
use serde_json::Value;
use tokio::task::AbortHandle;
use ts_rs::TS;

use crate::ui_gate::{Batch, run_projection};

pub const UI_PLAYER_LOAD_KEY: &str = "ui.player_load";

const STEP: Duration = Duration::from_millis(150);

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct PlayerLoadView {
    pub percent: Option<u8>,
}

pub fn register(app: &mut Builder) -> AbortHandle {
    let store = app.store().clone();
    let (initial, mut file) = read_load(&store);
    let slice: Slice<PlayerLoadView> = app.slice(UI_PLAYER_LOAD_KEY, initial);
    let mut pace = Pace::new(initial);
    let drawing = app.watch_drawing();
    app.runtime()
        .spawn(async move {
            run_projection(store.clone(), drawing, move |batch| {
                if let Batch::Keys(keys) = &batch
                    && !keys.iter().any(|key| is_relevant(key, file.as_deref()))
                {
                    return;
                }
                let (next, next_file) = read_load(&store);
                file = next_file;
                if pace.admit(next, Instant::now()) {
                    slice.set(next);
                }
            })
            .await;
        })
        .abort_handle()
}

fn is_relevant(key: &str, file: Option<&str>) -> bool {
    key == DECK_KEY
        || key
            .strip_prefix(DOWNLOAD_PREFIX)
            .is_some_and(|urn| Some(urn) == file)
}

fn read_load(store: &Store) -> (PlayerLoadView, Option<String>) {
    let deck = store.get(DECK_KEY);
    let deck = deck.as_ref().map(|slice| &*slice.value);
    let file = deck
        .and_then(|value| value.get("file"))
        .and_then(Value::as_str)
        .map(ToOwned::to_owned);
    let loading = deck
        .and_then(|value| value.get("loading"))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let row = file
        .as_deref()
        .filter(|_| loading)
        .and_then(|urn| store.get(&format!("{DOWNLOAD_PREFIX}{urn}")));
    let percent = row.map(|slice| {
        percent_of(
            slice
                .value
                .get("progress")
                .and_then(Value::as_f64)
                .unwrap_or(0.0),
        )
    });
    (PlayerLoadView { percent }, file)
}

fn percent_of(progress: f64) -> u8 {
    if progress.is_finite() {
        (progress.clamp(0.0, 1.0) * 100.0).round() as u8
    } else {
        0
    }
}

struct Pace {
    shown: PlayerLoadView,
    at: Option<Instant>,
}

impl Pace {
    fn new(shown: PlayerLoadView) -> Self {
        Self { shown, at: None }
    }

    fn admit(&mut self, next: PlayerLoadView, now: Instant) -> bool {
        if next == self.shown {
            return false;
        }
        let step =
            self.shown.percent.is_some() && next.percent.is_some() && next.percent != Some(100);
        if step && self.at.is_some_and(|at| now.duration_since(at) < STEP) {
            return false;
        }
        self.shown = next;
        self.at = Some(now);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view(percent: Option<u8>) -> PlayerLoadView {
        PlayerLoadView { percent }
    }

    #[test]
    fn progress_rounds_to_a_clamped_percent() {
        assert_eq!(percent_of(0.0), 0);
        assert_eq!(percent_of(0.004), 0);
        assert_eq!(percent_of(0.466), 47);
        assert_eq!(percent_of(1.0), 100);
        assert_eq!(percent_of(1.7), 100);
        assert_eq!(percent_of(-0.2), 0);
        assert_eq!(percent_of(f64::NAN), 0);
    }

    #[test]
    fn steps_are_throttled_but_start_end_and_full_pass_at_once() {
        let start = Instant::now();
        let mut pace = Pace::new(view(None));
        assert!(pace.admit(view(Some(0)), start));
        assert!(!pace.admit(view(Some(0)), start));
        assert!(!pace.admit(view(Some(3)), start + Duration::from_millis(40)));
        assert!(!pace.admit(view(Some(9)), start + Duration::from_millis(140)));
        assert!(pace.admit(view(Some(12)), start + STEP));
        assert!(pace.admit(view(Some(100)), start + STEP));
        assert!(pace.admit(view(None), start + STEP));
        assert!(pace.admit(view(Some(0)), start + STEP));
        assert_eq!(pace.shown, view(Some(0)));
    }
}
