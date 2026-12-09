use sc_app::App;
use sc_library::{Library, ListKey};

use super::build::{BuildInput, RawMoment, build_view, collect_moments};
use super::controller::MomentsController;
use super::effects::{current_share, spawn_play, spawn_tint, spawn_waveform};
use super::state::{MomentsState, abort_opt, replace_task};
use super::types::MomentsView;
use crate::ui_collection::helpers::set_if_changed;

const REFILL_AT: usize = 3;
pub(super) const AUTO_FADE_MS: u64 = 1400;
pub(super) const SWIPE_FADE_MS: u64 = 450;

pub(super) fn list_key_of(g: &MomentsState) -> ListKey {
    ListKey::Moments {
        start: g.start_urn.clone(),
    }
}

fn build_from(app: &App, g: &MomentsState) -> (MomentsView, Vec<RawMoment>) {
    let key = list_key_of(g);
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

pub(super) fn push_only(app: &App, g: &MomentsState) {
    if !g.mounted || !app.drawing() {
        return;
    }
    if let Some(slice) = g.slice.as_ref() {
        set_if_changed(slice, build_from(app, g).0);
    }
}

pub(super) fn run_sync(
    ctrl: &MomentsController,
    app: &App,
    g: &mut MomentsState,
    crossfade_ms: u64,
) {
    if !g.mounted {
        return;
    }
    let (_, _, _, items) = collect_moments(app.store(), &list_key_of(g));
    let plan = g.plan_sync(&items, app.drawing());
    push_only(app, g);
    let Some(active) = plan.active else {
        crate::ui_scene::set_moments_scene(app, None, None);
        return;
    };
    crate::ui_scene::set_moments_scene(app, active.cover_raw.clone(), plan.scene_tint);
    if plan.should_wave
        && let Some(url) = active.waveform_url.clone()
    {
        replace_task(
            &mut g.wave_task,
            spawn_waveform(ctrl, app, active.urn.clone(), url),
        );
    }
    if plan.should_tint
        && let Some(url) = active.cover_raw.clone()
    {
        replace_task(
            &mut g.tint_task,
            spawn_tint(ctrl, app, active.urn.clone(), url),
        );
    }
    if plan.should_play {
        replace_task(
            &mut g.play_task,
            spawn_play(ctrl, app, active, crossfade_ms, plan.next_videos),
        );
    }
}

pub(super) fn run_step(
    ctrl: &MomentsController,
    app: &App,
    g: &mut MomentsState,
    delta: i32,
    auto_end: bool,
) -> bool {
    if !g.mounted {
        return false;
    }
    let key = list_key_of(g);
    let (_, _, _, items) = collect_moments(app.store(), &key);
    if items.is_empty() {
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
    let library = app.state::<Library>();
    if delta > 0 || auto_end {
        let share = current_share(app, &items[from]);
        library.moment_leave(&items[from].urn, share, auto_end);
    }
    if items.len().saturating_sub(target + 1) < REFILL_AT {
        library.more(&key);
    }
    let fade = if auto_end {
        AUTO_FADE_MS
    } else {
        SWIPE_FADE_MS
    };
    run_sync(ctrl, app, g, fade);
    true
}
