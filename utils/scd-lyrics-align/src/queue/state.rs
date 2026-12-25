use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use tokio::sync::Notify;

use crate::types::{
    LyricsAlignActiveJob, LyricsAlignAutoPausedReason, LyricsAlignError, LyricsAlignErrorKind,
    LyricsAlignJobsView, LyricsAlignLoad, LyricsAlignPhase,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunOutcome {
    Completed,
    YieldedHighLoad,
    Other,
}

pub struct RunningJob {
    pub urn: String,
    pub title: Option<String>,
    pub phase: LyricsAlignPhase,
    pub percent: u8,
    pub auto: bool,
    pub cancel: Arc<AtomicBool>,
    pub cancel_notify: Arc<Notify>,
}

impl RunningJob {
    pub fn signal_cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);
        self.cancel_notify.notify_waiters();
    }
}

#[derive(Default)]
pub struct QueueState {
    pub active: Option<RunningJob>,
    pub manual_queue: VecDeque<String>,
    pub observed_urn: Option<String>,
    pub auto_paused_reason: Option<LyricsAlignAutoPausedReason>,
    pub auto_paused_urn: Option<String>,
    pub load: Option<LyricsAlignLoad>,
    pub last_error: Option<LyricsAlignError>,
    pub stopped: bool,
}

impl QueueState {
    pub fn enqueue_manual(&mut self, urn: String) -> Option<LyricsAlignJobsView> {
        if let Some(active) = &self.active {
            if active.urn == urn {
                return None;
            }
            if active.auto {
                active.signal_cancel();
            }
        }
        if !self.manual_queue.iter().any(|u| u == &urn) {
            self.manual_queue.push_back(urn);
        }
        self.last_error = None;
        Some(self.snapshot())
    }

    pub fn cancel(&mut self, urn: Option<String>) -> LyricsAlignJobsView {
        match urn.filter(|u| !u.is_empty()) {
            Some(target) => {
                if let Some(active) = &self.active
                    && active.urn == target
                {
                    active.signal_cancel();
                }
                self.manual_queue.retain(|u| u != &target);
            }
            None => {
                if let Some(active) = &self.active {
                    active.signal_cancel();
                }
                self.manual_queue.clear();
            }
        }
        self.snapshot()
    }

    pub fn shutdown(&mut self) {
        self.stopped = true;
        if let Some(active) = &self.active {
            active.signal_cancel();
        }
        self.manual_queue.clear();
    }

    pub fn set_auto_pause(
        &mut self,
        reason: Option<LyricsAlignAutoPausedReason>,
        urn: Option<String>,
        load: Option<LyricsAlignLoad>,
    ) -> Option<LyricsAlignJobsView> {
        if self.auto_paused_reason == reason && self.auto_paused_urn == urn && self.load == load {
            return None;
        }
        self.auto_paused_reason = reason;
        self.auto_paused_urn = urn;
        self.load = load;
        Some(self.snapshot())
    }

    pub fn update_progress(
        &mut self,
        phase: LyricsAlignPhase,
        percent: u8,
    ) -> Option<LyricsAlignJobsView> {
        let active = self.active.as_mut()?;
        if active.phase == phase && active.percent == percent {
            return None;
        }
        active.phase = phase;
        active.percent = percent;
        Some(self.snapshot())
    }

    pub fn mark_failed(
        &mut self,
        urn: &str,
        kind: LyricsAlignErrorKind,
        auto: bool,
    ) -> LyricsAlignJobsView {
        self.active = None;
        if !auto {
            self.last_error = Some(LyricsAlignError {
                urn: urn.to_owned(),
                kind,
            });
        }
        self.snapshot()
    }

    pub fn snapshot(&self) -> LyricsAlignJobsView {
        LyricsAlignJobsView {
            active: self.active.as_ref().map(|a| LyricsAlignActiveJob {
                urn: a.urn.clone(),
                title: a.title.clone(),
                phase: a.phase,
                percent: a.percent,
                auto: a.auto,
            }),
            queued: self.manual_queue.iter().cloned().collect(),
            auto_paused_reason: self.auto_paused_reason,
            auto_paused_urn: self.auto_paused_urn.clone(),
            load: self.load,
            last_error: self.last_error.clone(),
        }
    }
}
