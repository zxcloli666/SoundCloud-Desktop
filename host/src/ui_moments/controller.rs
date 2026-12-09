use std::sync::{Arc, Mutex, PoisonError};

use sc_app::{App, Slice};
use sc_library::{Library, ListKey};
use sc_player::{PlayerPreviewKind, PlayerPreviewPause, PlayerPreviewStop};
use tokio::task::AbortHandle;

use super::build::{BuildInput, RawMoment, build_view};
use super::effects::{current_share, dispatch_bg, spawn_play, spawn_tint, spawn_waveform};
use super::state::{MomentsState, abort_opt, replace_task};
use super::types::MomentsView;
use crate::ui_collection::helpers::set_if_changed;

const REFILL_AT: usize = 3;
const AUTO_FADE_MS: u64 = 1400;
const SWIPE_FADE_MS: u64 = 450;

#[derive(Clone)]
pub(crate) struct MomentsController {
    state: Arc<Mutex<MomentsState>>,
    slice: Arc<Mutex<Option<Slice<MomentsView>>>>,
}

impl MomentsController {
    pub(crate) fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(MomentsState::default())),
            slice: Arc::new(Mutex::new(None)),
        }
    }

    pub(crate) fn attach(&self, slice: Slice<MomentsView>) {
        *self.slice.lock().unwrap_or_else(PoisonError::into_inner) = Some(slice);
    }

    pub(crate) fn is_mounted(&self) -> bool {
        self.lock().mounted
    }

    pub(crate) fn list_key(&self) -> ListKey {
        ListKey::Moments {
            start: self.lock().start_urn.clone(),
        }
    }

    pub(crate) fn set_mounted(&self, app: &App, mounted: bool, start_urn: Option<String>) {
        let prev_key = {
            let mut g = self.lock();
            if g.mounted == mounted && (!mounted || g.start_urn == start_urn) {
                return;
            }
            g.mounted = mounted;
            g.start_urn = if mounted { start_urn } else { None };
            g.reset_cursor();
            abort_opt(&mut g.wave_task);
            abort_opt(&mut g.tint_task);
            g.opened.take()
        };
        let library = app.state::<Library>();
        if let Some(old) = prev_key {
            library.close(&old);
        }
        if mounted {
            let key = self.list_key();
            self.lock().opened = Some(key.clone());
            library.open(key);
            self.sync(app, AUTO_FADE_MS);
        } else {
            crate::ui_scene::set_moments_scene(app, None, None);
            let stop = PlayerPreviewStop {
                fade_ms: 400,
                kind: Some(PlayerPreviewKind::Moment),
            };
            dispatch_bg(app, "preview.stop", stop);
        }
    }

    pub(crate) fn reload(&self, app: &App) {
        let key = {
            let mut g = self.lock();
            g.reset_cursor();
            g.opened.clone().unwrap_or(ListKey::Moments { start: None })
        };
        app.state::<Library>().refresh(&key);
        self.sync(app, AUTO_FADE_MS);
    }

    pub(crate) fn step(&self, app: &App, delta: i32, auto_end: bool) -> bool {
        let key = self.list_key();
        let (_, _, _, items) = super::build::collect_moments(app.store(), &key);
        if items.is_empty() {
            return false;
        }
        let (from_item, next_idx) = {
            let mut g = self.lock();
            if !g.mounted {
                return false;
            }
            let from = g.index.min(items.len() - 1);
            let target = if delta > 0 {
                from.saturating_add(delta as usize)
            } else {
                from.saturating_sub(delta.unsigned_abs() as usize)
            };
            if target >= items.len() || target == from {
                return false;
            }
            g.index = target;
            g.direction = if delta > 0 { 1 } else { -1 };
            g.loading_urn = None;
            g.failed_urn = None;
            g.handed_urn = None;
            abort_opt(&mut g.fail_task);
            (items[from].clone(), target)
        };
        if delta > 0 || auto_end {
            let share = current_share(app, &from_item);
            app.state::<Library>()
                .moment_leave(&from_item.urn, share, auto_end);
        }
        if items.len().saturating_sub(next_idx + 1) < REFILL_AT {
            app.state::<Library>().more(&key);
        }
        self.sync(
            app,
            if auto_end {
                AUTO_FADE_MS
            } else {
                SWIPE_FADE_MS
            },
        );
        true
    }

    pub(crate) fn current_moment(&self, app: &App) -> Option<RawMoment> {
        let (_, _, _, items) = super::build::collect_moments(app.store(), &self.list_key());
        let idx = self.lock().index;
        items.get(idx.min(items.len().saturating_sub(1))).cloned()
    }

    pub(crate) fn mark_handed(&self, app: &App, urn: &str) {
        let mut g = self.lock();
        g.handed_urn = Some(urn.to_owned());
        g.loading_urn = None;
        abort_opt(&mut g.play_task);
        abort_opt(&mut g.fail_task);
        drop(g);
        self.push_only(app);
    }

    pub(crate) fn finish_loading(&self, app: &App, urn: &str) {
        let mut g = self.lock();
        if g.loading_urn.as_deref() != Some(urn) {
            return;
        }
        g.loading_urn = None;
        drop(g);
        self.push_only(app);
    }

    pub(crate) fn mark_failed(&self, app: &App, urn: String) {
        let mut g = self.lock();
        if g.loading_urn.as_deref() == Some(urn.as_str()) {
            g.loading_urn = None;
        }
        if g.played_urn.as_deref() == Some(urn.as_str()) {
            g.failed_urn = Some(urn);
        }
        drop(g);
        self.push_only(app);
    }

    pub(crate) fn finish_waveform(&self, app: &App, urn: String, bars: Vec<f32>) {
        let mut g = self.lock();
        g.waveform_for = Some(urn);
        g.waveform_bars = bars;
        drop(g);
        self.push_only(app);
    }

    pub(crate) fn finish_tint(&self, app: &App, urn: String, colors: [String; 2]) {
        let active_cover = {
            let mut g = self.lock();
            g.tint_for = Some(urn.clone());
            g.tint_colors = Some(colors.clone());
            if !g.mounted || g.played_urn.as_deref() != Some(urn.as_str()) {
                return;
            }
            let (_, _, _, items) = super::build::collect_moments(
                app.store(),
                &ListKey::Moments {
                    start: g.start_urn.clone(),
                },
            );
            let idx = g.index.min(items.len().saturating_sub(1));
            items.get(idx).and_then(|m| m.cover_raw.clone())
        };
        crate::ui_scene::set_moments_scene(app, active_cover, Some(colors));
    }

    pub(crate) fn still_on(&self, urn: &str) -> bool {
        let g = self.lock();
        g.mounted && g.played_urn.as_deref() == Some(urn)
    }

    pub(crate) fn set_fail_task(&self, handle: Option<AbortHandle>) {
        let mut g = self.lock();
        abort_opt(&mut g.fail_task);
        g.fail_task = handle;
    }

    pub(crate) fn on_preview_ended(&self, app: &App, urn: &str) {
        if !self.still_on(urn) || self.step(app, 1, true) {
            return;
        }
        dispatch_bg(app, "preview.pause", PlayerPreviewPause { paused: true });
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, MomentsState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn build_from(app: &App, g: &MomentsState) -> (MomentsView, Vec<RawMoment>) {
        let key = ListKey::Moments {
            start: g.start_urn.clone(),
        };
        build_view(
            app.store(),
            &BuildInput {
                key: &key,
                index: g.index,
                direction: g.direction,
                loading_urn: g.loading_urn.as_deref(),
                handed_urn: g.handed_urn.as_deref(),
                failed_urn: g.failed_urn.as_deref(),
                waveform_for: g.waveform_for.as_deref(),
                waveform_bars: &g.waveform_bars,
            },
        )
    }

    fn push_slice(&self, app: &App, view: MomentsView) {
        if !app.drawing() {
            return;
        }
        let guard = self.slice.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(slice) = guard.as_ref() {
            set_if_changed(slice, view);
        }
    }

    pub(crate) fn push_only(&self, app: &App) {
        let view = {
            let g = self.lock();
            if !g.mounted {
                return;
            }
            Self::build_from(app, &g).0
        };
        self.push_slice(app, view);
    }

    pub(crate) fn sync(&self, app: &App, crossfade_ms: u64) {
        let (view, plan) = {
            let mut g = self.lock();
            if !g.mounted {
                return;
            }
            let key = ListKey::Moments {
                start: g.start_urn.clone(),
            };
            let (_, _, _, items) = super::build::collect_moments(app.store(), &key);
            let plan = g.plan_sync(&items, app.drawing());
            (Self::build_from(app, &g).0, plan)
        };

        self.push_slice(app, view);
        let Some(active) = plan.active else {
            crate::ui_scene::set_moments_scene(app, None, None);
            return;
        };
        crate::ui_scene::set_moments_scene(app, active.cover_raw.clone(), plan.scene_tint);
        if plan.should_wave
            && let Some(url) = active.waveform_url.clone()
        {
            let handle = spawn_waveform(self, app, active.urn.clone(), url);
            replace_task(&mut self.lock().wave_task, handle);
        }
        if plan.should_tint
            && let Some(url) = active.cover_raw.clone()
        {
            let handle = spawn_tint(self, app, active.urn.clone(), url);
            replace_task(&mut self.lock().tint_task, handle);
        }
        if plan.should_play {
            let handle = spawn_play(self, app, active, crossfade_ms, plan.next_videos);
            replace_task(&mut self.lock().play_task, handle);
        }
    }
}
