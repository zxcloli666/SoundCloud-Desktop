use super::machine::MinimizeMachine;
use super::types::{CaptureOutcome, CapturePurpose, MinimizePhase, UnloadDecision, WaitReason};

impl MinimizeMachine {
    pub fn on_occluded(&mut self, has_webview: bool) -> Option<u64> {
        match self.phase {
            MinimizePhase::Active | MinimizePhase::Restoring if has_webview => {
                let seq = self.next_seq();
                self.phase = MinimizePhase::Waiting {
                    seq,
                    reason: WaitReason::Occluded,
                };
                Some(seq)
            }
            _ => None,
        }
    }

    pub fn on_unload_timer(
        &mut self,
        seq: u64,
        window_visible: bool,
        minimized: bool,
        occluded: bool,
    ) -> UnloadDecision {
        match self.phase {
            MinimizePhase::Waiting {
                seq: cur,
                reason: WaitReason::Minimized,
            } if cur == seq => {
                if !window_visible || !minimized {
                    return UnloadDecision::Ignore;
                }
                self.mark_unloaded();
                UnloadDecision::UnloadNow
            }
            MinimizePhase::Waiting {
                seq: cur,
                reason: WaitReason::Occluded,
            } if cur == seq => {
                if !window_visible {
                    return UnloadDecision::Ignore;
                }
                if !occluded && !minimized {
                    return UnloadDecision::RestoreVisible;
                }
                if self.webview_painted && !self.snapshot_displayed && !minimized {
                    let cap_seq = self.next_seq();
                    self.phase = MinimizePhase::Capturing {
                        seq: cap_seq,
                        purpose: CapturePurpose::BeforeUnload,
                    };
                    UnloadDecision::CaptureThenUnload(cap_seq)
                } else {
                    self.mark_unloaded();
                    UnloadDecision::UnloadNow
                }
            }
            _ => UnloadDecision::Ignore,
        }
    }

    pub(super) fn finish_unload_capture(
        &mut self,
        still_hidden_for_unload: bool,
    ) -> CaptureOutcome {
        if still_hidden_for_unload {
            self.mark_unloaded();
            CaptureOutcome::UnloadNow
        } else {
            self.phase = MinimizePhase::Active;
            CaptureOutcome::CancelUnload
        }
    }

    fn mark_unloaded(&mut self) {
        self.phase = MinimizePhase::Unloaded;
        self.webview_painted = false;
        self.snapshot_displayed = true;
    }
}
