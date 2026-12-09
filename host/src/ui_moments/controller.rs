use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use sc_app::{App, Slice};
use sc_library::{Library, ListKey};
use sc_player::{PlayerPreviewKind, PlayerPreviewPause, PlayerPreviewStop};

use super::build::{RawMoment, collect_moments};
use super::effects::dispatch_bg;
use super::state::{MomentsState, abort_opt, replace_task};
use super::sync::{AUTO_FADE_MS, list_key_of, push_only, run_step, run_sync};
use super::types::MomentsView;
use crate::ui_scene::set_moments_scene;

const FAILED_SKIP_DELAY: Duration = Duration::from_millis(1200);

#[derive(Clone)]
pub(crate) struct MomentsController {
    state: Arc<Mutex<MomentsState>>,
}

impl MomentsController {
    pub(crate) fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(MomentsState::default())),
        }
    }

    pub(crate) fn attach(&self, slice: Slice<MomentsView>) {
        self.lock().slice = Some(slice);
    }

    pub(crate) fn set_mounted(&self, app: &App, mounted: bool, start_urn: Option<String>) {
        let mut g = self.lock();
        if g.mounted == mounted && (!mounted || g.start_urn == start_urn) {
            return;
        }
        g.mounted = mounted;
        g.start_urn = if mounted { start_urn } else { None };
        g.reset_cursor();
        abort_opt(&mut g.wave_task);
        abort_opt(&mut g.tint_task);
        let library = app.state::<Library>();
        if let Some(old) = g.opened.take() {
            library.close(&old);
        }
        if mounted {
            let key = list_key_of(&g);
            g.opened = Some(key.clone());
            library.open(key);
            run_sync(self, app, &mut g, AUTO_FADE_MS);
        } else {
            set_moments_scene(app, None, None);
            let stop = PlayerPreviewStop {
                fade_ms: 400,
                kind: Some(PlayerPreviewKind::Moment),
            };
            dispatch_bg(app, "preview.stop", stop);
        }
    }

    pub(crate) fn reload(&self, app: &App) {
        let mut g = self.lock();
        g.reset_cursor();
        let key = g.opened.clone().unwrap_or(ListKey::Moments { start: None });
        app.state::<Library>().refresh(&key);
        run_sync(self, app, &mut g, AUTO_FADE_MS);
    }

    pub(crate) fn step(&self, app: &App, delta: i32, auto_end: bool) -> bool {
        run_step(self, app, &mut self.lock(), delta, auto_end)
    }

    pub(crate) fn sync(&self, app: &App, crossfade_ms: u64) {
        run_sync(self, app, &mut self.lock(), crossfade_ms);
    }

    pub(crate) fn current_moment(&self, app: &App) -> Option<RawMoment> {
        let g = self.lock();
        let (_, _, _, items) = collect_moments(app.store(), &list_key_of(&g));
        items
            .get(g.index.min(items.len().saturating_sub(1)))
            .cloned()
    }

    pub(crate) fn mark_handed(&self, app: &App, urn: &str) {
        let mut g = self.lock();
        g.handed_urn = Some(urn.to_owned());
        g.loading_urn = None;
        abort_opt(&mut g.play_task);
        abort_opt(&mut g.fail_task);
        push_only(app, &g);
    }

    pub(crate) fn finish_loading(&self, app: &App, urn: &str) {
        let mut g = self.lock();
        if g.loading_urn.as_deref() != Some(urn) {
            return;
        }
        g.loading_urn = None;
        push_only(app, &g);
    }

    pub(crate) fn play_failed(&self, app: &App, urn: String) {
        let mut g = self.lock();
        if g.loading_urn.as_deref() == Some(urn.as_str()) {
            g.loading_urn = None;
        }
        if g.played_urn.as_deref() != Some(urn.as_str()) {
            push_only(app, &g);
            return;
        }
        g.failed_urn = Some(urn.clone());
        push_only(app, &g);
        if !g.mounted {
            return;
        }
        let this = self.clone();
        let skip_app = app.clone();
        let skip = app
            .runtime()
            .spawn(async move {
                tokio::time::sleep(FAILED_SKIP_DELAY).await;
                this.skip_failed(&skip_app, &urn);
            })
            .abort_handle();
        replace_task(&mut g.fail_task, skip);
    }

    fn skip_failed(&self, app: &App, urn: &str) {
        let mut g = self.lock();
        if g.mounted && g.played_urn.as_deref() == Some(urn) {
            run_step(self, app, &mut g, 1, false);
        }
    }

    pub(crate) fn finish_waveform(&self, app: &App, urn: String, bars: Vec<f32>) {
        let mut g = self.lock();
        g.waveform_for = Some(urn);
        g.waveform_bars = bars;
        push_only(app, &g);
    }

    pub(crate) fn finish_tint(&self, app: &App, urn: String, colors: [String; 2]) {
        let mut g = self.lock();
        g.tint_for = Some(urn.clone());
        g.tint_colors = Some(colors.clone());
        if !g.mounted || g.played_urn.as_deref() != Some(urn.as_str()) {
            return;
        }
        let (_, _, _, items) = collect_moments(app.store(), &list_key_of(&g));
        let idx = g.index.min(items.len().saturating_sub(1));
        let cover = items.get(idx).and_then(|m| m.cover_raw.clone());
        set_moments_scene(app, cover, Some(colors));
    }

    pub(crate) fn on_preview_ended(&self, app: &App, urn: &str) {
        let mut g = self.lock();
        if !g.mounted || g.played_urn.as_deref() != Some(urn) {
            return;
        }
        if !run_step(self, app, &mut g, 1, true) {
            dispatch_bg(app, "preview.pause", PlayerPreviewPause { paused: true });
        }
    }

    fn lock(&self) -> MutexGuard<'_, MomentsState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
