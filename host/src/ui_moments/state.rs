use sc_app::Slice;
use sc_library::ListKey;
use tokio::task::AbortHandle;

use super::build::RawMoment;
use super::types::MomentsView;

const PREFETCH_AHEAD: usize = 2;

pub(crate) struct SyncPlan {
    pub active: Option<RawMoment>,
    pub next_videos: Vec<String>,
    pub should_play: bool,
    pub should_wave: bool,
    pub should_tint: bool,
    pub scene_tint: Option<[String; 2]>,
}

#[derive(Default)]
pub(crate) struct MomentsState {
    pub mounted: bool,
    pub start_urn: Option<String>,
    pub opened: Option<ListKey>,
    pub index: usize,
    pub direction: i8,
    pub played_urn: Option<String>,
    pub loading_urn: Option<String>,
    pub handed_urn: Option<String>,
    pub failed_urn: Option<String>,
    pub waveform_for: Option<String>,
    pub waveform_bars: Vec<f32>,
    pub tint_for: Option<String>,
    pub tint_colors: Option<[String; 2]>,
    pub play_task: Option<AbortHandle>,
    pub wave_task: Option<AbortHandle>,
    pub tint_task: Option<AbortHandle>,
    pub fail_task: Option<AbortHandle>,
    pub slice: Option<Slice<MomentsView>>,
}

impl MomentsState {
    pub(crate) fn reset_cursor(&mut self) {
        self.index = 0;
        self.direction = 0;
        self.played_urn = None;
        self.loading_urn = None;
        self.handed_urn = None;
        self.failed_urn = None;
        abort_opt(&mut self.play_task);
        abort_opt(&mut self.fail_task);
    }

    pub(crate) fn plan_sync(&mut self, items: &[RawMoment], drawing: bool) -> SyncPlan {
        let clamped = if items.is_empty() {
            0
        } else {
            self.index.min(items.len() - 1)
        };
        let active = items.get(clamped).cloned();
        let Some(m) = &active else {
            return SyncPlan {
                active: None,
                next_videos: Vec::new(),
                should_play: false,
                should_wave: false,
                should_tint: false,
                scene_tint: None,
            };
        };
        let should_play = self.played_urn.as_deref() != Some(m.urn.as_str());
        if should_play {
            self.played_urn = Some(m.urn.clone());
            self.loading_urn = Some(m.urn.clone());
        }
        let should_wave = drawing
            && self.waveform_for.as_deref() != Some(m.urn.as_str())
            && m.waveform_url.is_some();
        let should_tint =
            drawing && self.tint_for.as_deref() != Some(m.urn.as_str()) && m.cover_raw.is_some();
        let scene_tint = (self.tint_for.as_deref() == Some(m.urn.as_str()))
            .then(|| self.tint_colors.clone())
            .flatten();
        let next_videos = if should_play {
            items
                .iter()
                .skip(clamped + 1)
                .take(PREFETCH_AHEAD)
                .filter_map(|it| it.first_video_url.clone())
                .collect()
        } else {
            Vec::new()
        };
        SyncPlan {
            active,
            next_videos,
            should_play,
            should_wave,
            should_tint,
            scene_tint,
        }
    }
}

pub(crate) fn replace_task(slot: &mut Option<AbortHandle>, next: AbortHandle) {
    if let Some(prev) = slot.replace(next) {
        prev.abort();
    }
}

pub(crate) fn abort_opt(slot: &mut Option<AbortHandle>) {
    if let Some(h) = slot.take() {
        h.abort();
    }
}
