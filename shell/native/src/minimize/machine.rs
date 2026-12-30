use super::types::{
    CaptureOutcome, CapturePurpose, MinimizeDecision, MinimizePhase, RestoreDecision, WaitReason,
};

pub struct MinimizeMachine {
    pub(super) phase: MinimizePhase,
    pub(super) seq: u64,
    pub(super) webview_painted: bool,
    pub(super) snapshot_displayed: bool,
}

impl Default for MinimizeMachine {
    fn default() -> Self {
        Self::new()
    }
}

impl MinimizeMachine {
    pub fn new() -> Self {
        Self {
            phase: MinimizePhase::Active,
            seq: 0,
            webview_painted: false,
            snapshot_displayed: false,
        }
    }

    pub fn phase(&self) -> MinimizePhase {
        self.phase
    }

    pub fn is_restoring(&self) -> bool {
        self.phase == MinimizePhase::Restoring
    }

    pub fn is_unloaded(&self) -> bool {
        self.phase == MinimizePhase::Unloaded
    }

    pub fn is_snapshot_displayed(&self) -> bool {
        self.snapshot_displayed
    }

    pub fn is_minimized_phase(&self) -> bool {
        matches!(
            self.phase,
            MinimizePhase::Waiting {
                reason: WaitReason::Minimized,
                ..
            } | MinimizePhase::Retained
                | MinimizePhase::Unloaded
        )
    }

    pub fn needs_restore_on_visible(&self) -> bool {
        matches!(
            self.phase,
            MinimizePhase::Waiting { .. }
                | MinimizePhase::Retained
                | MinimizePhase::Unloaded
                | MinimizePhase::Capturing {
                    purpose: CapturePurpose::BeforeUnload,
                    ..
                }
        )
    }

    pub fn is_capturing(&self) -> bool {
        matches!(self.phase, MinimizePhase::Capturing { .. })
    }

    pub fn can_capture(&self, has_webview: bool) -> bool {
        matches!(
            self.phase,
            MinimizePhase::Active
                | MinimizePhase::Waiting {
                    reason: WaitReason::Occluded,
                    ..
                }
        ) && has_webview
            && self.webview_painted
            && !self.snapshot_displayed
    }

    pub fn on_webview_created_fresh(&mut self) {
        self.webview_painted = false;
    }

    pub fn on_webview_painted(&mut self) -> bool {
        self.webview_painted = true;
        if self.phase == MinimizePhase::Restoring {
            self.phase = MinimizePhase::Active;
            self.snapshot_displayed = false;
            return true;
        }
        false
    }

    pub fn on_minimize_cmd(&mut self, has_webview: bool) -> MinimizeDecision {
        if self.can_enter_minimize() {
            if has_webview && self.webview_painted && !self.snapshot_displayed {
                let seq = self.next_seq();
                self.phase = MinimizePhase::Capturing {
                    seq,
                    purpose: CapturePurpose::BeforeMinimize,
                };
                return MinimizeDecision::CaptureThenMinimize(seq);
            }
            if has_webview {
                let seq = self.enter_minimized_wait();
                return MinimizeDecision::MinimizeAndArmUnload(seq);
            }
            return MinimizeDecision::MinimizeOnly;
        }
        if self.phase == MinimizePhase::Restoring {
            let seq = self.enter_minimized_wait();
            return MinimizeDecision::MinimizeAndArmUnload(seq);
        }
        MinimizeDecision::Ignore
    }

    pub fn on_os_will_minimize(
        &mut self,
        has_webview: bool,
        defer_os_minimize: bool,
    ) -> MinimizeDecision {
        if self.can_enter_minimize() {
            if has_webview && self.webview_painted && !self.snapshot_displayed {
                if defer_os_minimize {
                    let seq = self.next_seq();
                    self.phase = MinimizePhase::Capturing {
                        seq,
                        purpose: CapturePurpose::BeforeMinimize,
                    };
                    return MinimizeDecision::CaptureThenMinimize(seq);
                }
                let seq = self.enter_minimized_wait();
                return MinimizeDecision::CaptureAndArmUnload(seq);
            }
            if has_webview {
                let seq = self.enter_minimized_wait();
                return MinimizeDecision::ArmUnloadOnly(seq);
            }
            return MinimizeDecision::Ignore;
        }
        if self.phase == MinimizePhase::Restoring {
            let seq = self.enter_minimized_wait();
            return MinimizeDecision::ArmUnloadOnly(seq);
        }
        MinimizeDecision::Ignore
    }

    pub fn on_os_minimized(&mut self, has_webview: bool) -> MinimizeDecision {
        if (self.can_enter_minimize() && has_webview) || self.phase == MinimizePhase::Restoring {
            let seq = self.enter_minimized_wait();
            return MinimizeDecision::ArmUnloadOnly(seq);
        }
        MinimizeDecision::Ignore
    }

    pub fn on_capture_finished(
        &mut self,
        seq: u64,
        still_hidden_for_unload: bool,
    ) -> CaptureOutcome {
        match self.phase {
            MinimizePhase::Capturing {
                seq: cur,
                purpose: CapturePurpose::BeforeMinimize,
            } if cur == seq => {
                self.phase = MinimizePhase::Waiting {
                    seq,
                    reason: WaitReason::Minimized,
                };
                CaptureOutcome::Accept {
                    seq,
                    minimize_after: true,
                }
            }
            MinimizePhase::Capturing {
                seq: cur,
                purpose: CapturePurpose::BeforeUnload,
            } if cur == seq => self.finish_unload_capture(still_hidden_for_unload),
            MinimizePhase::Waiting {
                seq: cur,
                reason: WaitReason::Minimized | WaitReason::Occluded,
            } if cur == seq => CaptureOutcome::StoreLate,
            _ => CaptureOutcome::Discard,
        }
    }

    pub fn on_restore(&mut self, has_webview: bool) -> RestoreDecision {
        match self.phase {
            MinimizePhase::Capturing { .. } => {
                self.next_seq();
                self.phase = MinimizePhase::Active;
                RestoreDecision::CancelPending
            }
            MinimizePhase::Retained | MinimizePhase::Waiting { .. } => {
                self.restore_from_wait(has_webview)
            }
            MinimizePhase::Unloaded => {
                let seq = self.next_seq();
                self.phase = MinimizePhase::Restoring;
                self.webview_painted = false;
                self.snapshot_displayed = true;
                RestoreDecision::RecreateUnderSnapshot(seq)
            }
            MinimizePhase::Restoring => RestoreDecision::AlreadyRestoring,
            MinimizePhase::Active => RestoreDecision::NormalShow,
        }
    }

    pub fn on_swap_fallback(&mut self, seq: u64) -> bool {
        if self.phase == MinimizePhase::Restoring && self.seq == seq {
            self.phase = MinimizePhase::Active;
            self.snapshot_displayed = false;
            return true;
        }
        false
    }

    pub fn retain_minimized(&mut self) {
        self.next_seq();
        self.phase = MinimizePhase::Retained;
    }

    pub fn on_hide_to_tray(&mut self) {
        self.next_seq();
        self.phase = MinimizePhase::Active;
        self.webview_painted = false;
        self.snapshot_displayed = false;
    }

    pub(super) fn next_seq(&mut self) -> u64 {
        self.seq = self.seq.wrapping_add(1);
        self.seq
    }

    fn can_enter_minimize(&self) -> bool {
        matches!(
            self.phase,
            MinimizePhase::Active
                | MinimizePhase::Waiting {
                    reason: WaitReason::Occluded,
                    ..
                }
                | MinimizePhase::Capturing {
                    purpose: CapturePurpose::BeforeUnload,
                    ..
                }
        )
    }

    fn enter_minimized_wait(&mut self) -> u64 {
        let seq = self.next_seq();
        self.phase = MinimizePhase::Waiting {
            seq,
            reason: WaitReason::Minimized,
        };
        seq
    }

    fn restore_from_wait(&mut self, has_webview: bool) -> RestoreDecision {
        let seq = self.next_seq();
        if !self.snapshot_displayed {
            self.phase = MinimizePhase::Active;
            return RestoreDecision::CancelQuick;
        }
        if self.webview_painted && has_webview {
            self.phase = MinimizePhase::Active;
            self.snapshot_displayed = false;
            return RestoreDecision::SwapAlreadyPainted;
        }
        self.phase = MinimizePhase::Restoring;
        if has_webview {
            RestoreDecision::ResumeRestoring(seq)
        } else {
            RestoreDecision::RecreateUnderSnapshot(seq)
        }
    }
}
