use std::time::Duration;

pub const MINIMIZE_UNLOAD_DELAY: Duration = Duration::from_secs(30);
pub const SNAPSHOT_CAPTURE_TIMEOUT: Duration = Duration::from_millis(300);
pub const RESTORE_SWAP_FALLBACK: Duration = Duration::from_secs(10);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MinimizePhase {
    Active,
    Capturing { seq: u64, minimize_after: bool },
    MinimizedWaiting { seq: u64 },
    Unloaded,
    Restoring,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MinimizeEvent {
    SnapshotReady(u64),
    CaptureTimeout(u64),
    UnloadTimer(u64),
    SwapFallback(u64),
    OsWillMinimize,
    OsMinimized,
    OsRestored,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MinimizeDecision {
    CaptureThenMinimize(u64),
    CaptureAndArmUnload(u64),
    MinimizeAndArmUnload(u64),
    ArmUnloadOnly(u64),
    MinimizeOnly,
    Ignore,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureOutcome {
    Accept { seq: u64, minimize_after: bool },
    StoreLate,
    Discard,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RestoreDecision {
    CancelPending,
    CancelQuick,
    SwapAlreadyPainted,
    ResumeRestoring(u64),
    RecreateUnderSnapshot(u64),
    AlreadyRestoring,
    NormalShow,
}

pub struct MinimizeMachine {
    phase: MinimizePhase,
    seq: u64,
    webview_painted: bool,
    snapshot_displayed: bool,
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
            MinimizePhase::MinimizedWaiting { .. } | MinimizePhase::Unloaded
        )
    }

    pub fn is_capturing(&self) -> bool {
        matches!(self.phase, MinimizePhase::Capturing { .. })
    }

    pub fn can_capture(&self, has_webview: bool) -> bool {
        self.phase == MinimizePhase::Active && has_webview && self.webview_painted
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
        match self.phase {
            MinimizePhase::Active => {
                if has_webview && self.webview_painted {
                    let seq = self.next_seq();
                    self.phase = MinimizePhase::Capturing {
                        seq,
                        minimize_after: true,
                    };
                    MinimizeDecision::CaptureThenMinimize(seq)
                } else if has_webview {
                    let seq = self.next_seq();
                    self.phase = MinimizePhase::MinimizedWaiting { seq };
                    MinimizeDecision::MinimizeAndArmUnload(seq)
                } else {
                    MinimizeDecision::MinimizeOnly
                }
            }
            MinimizePhase::Restoring => {
                let seq = self.next_seq();
                self.phase = MinimizePhase::MinimizedWaiting { seq };
                MinimizeDecision::MinimizeAndArmUnload(seq)
            }
            MinimizePhase::Capturing { .. }
            | MinimizePhase::MinimizedWaiting { .. }
            | MinimizePhase::Unloaded => MinimizeDecision::Ignore,
        }
    }

    pub fn on_os_will_minimize(
        &mut self,
        has_webview: bool,
        defer_os_minimize: bool,
    ) -> MinimizeDecision {
        match self.phase {
            MinimizePhase::Active => {
                if has_webview && self.webview_painted {
                    let seq = self.next_seq();
                    if defer_os_minimize {
                        self.phase = MinimizePhase::Capturing {
                            seq,
                            minimize_after: true,
                        };
                        MinimizeDecision::CaptureThenMinimize(seq)
                    } else {
                        self.phase = MinimizePhase::MinimizedWaiting { seq };
                        MinimizeDecision::CaptureAndArmUnload(seq)
                    }
                } else if has_webview {
                    let seq = self.next_seq();
                    self.phase = MinimizePhase::MinimizedWaiting { seq };
                    MinimizeDecision::ArmUnloadOnly(seq)
                } else {
                    MinimizeDecision::Ignore
                }
            }
            MinimizePhase::Restoring => {
                let seq = self.next_seq();
                self.phase = MinimizePhase::MinimizedWaiting { seq };
                MinimizeDecision::ArmUnloadOnly(seq)
            }
            MinimizePhase::Capturing { .. }
            | MinimizePhase::MinimizedWaiting { .. }
            | MinimizePhase::Unloaded => MinimizeDecision::Ignore,
        }
    }

    pub fn on_os_minimized(&mut self, has_webview: bool) -> MinimizeDecision {
        match self.phase {
            MinimizePhase::Active if has_webview => {
                let seq = self.next_seq();
                self.phase = MinimizePhase::MinimizedWaiting { seq };
                MinimizeDecision::ArmUnloadOnly(seq)
            }
            MinimizePhase::Restoring => {
                let seq = self.next_seq();
                self.phase = MinimizePhase::MinimizedWaiting { seq };
                MinimizeDecision::ArmUnloadOnly(seq)
            }
            _ => MinimizeDecision::Ignore,
        }
    }

    pub fn on_capture_finished(&mut self, seq: u64) -> CaptureOutcome {
        match self.phase {
            MinimizePhase::Capturing {
                seq: cur,
                minimize_after,
            } if cur == seq => {
                self.phase = MinimizePhase::MinimizedWaiting { seq };
                CaptureOutcome::Accept {
                    seq,
                    minimize_after,
                }
            }
            MinimizePhase::MinimizedWaiting { seq: cur } if cur == seq => CaptureOutcome::StoreLate,
            _ => CaptureOutcome::Discard,
        }
    }

    pub fn on_unload_timer(&mut self, seq: u64, window_visible: bool, minimized: bool) -> bool {
        if self.phase != (MinimizePhase::MinimizedWaiting { seq }) || !window_visible || !minimized
        {
            return false;
        }
        self.phase = MinimizePhase::Unloaded;
        self.webview_painted = false;
        self.snapshot_displayed = true;
        true
    }

    pub fn on_restore(&mut self, has_webview: bool) -> RestoreDecision {
        match self.phase {
            MinimizePhase::Capturing { .. } => {
                self.next_seq();
                self.phase = MinimizePhase::Active;
                RestoreDecision::CancelPending
            }
            MinimizePhase::MinimizedWaiting { .. } => {
                let seq = self.next_seq();
                if self.snapshot_displayed {
                    if self.webview_painted && has_webview {
                        self.phase = MinimizePhase::Active;
                        self.snapshot_displayed = false;
                        RestoreDecision::SwapAlreadyPainted
                    } else if has_webview {
                        self.phase = MinimizePhase::Restoring;
                        RestoreDecision::ResumeRestoring(seq)
                    } else {
                        self.phase = MinimizePhase::Restoring;
                        RestoreDecision::RecreateUnderSnapshot(seq)
                    }
                } else {
                    self.phase = MinimizePhase::Active;
                    RestoreDecision::CancelQuick
                }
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

    pub fn on_hide_to_tray(&mut self) {
        self.next_seq();
        self.phase = MinimizePhase::Active;
        self.webview_painted = false;
        self.snapshot_displayed = false;
    }

    fn next_seq(&mut self) -> u64 {
        self.seq = self.seq.wrapping_add(1);
        self.seq
    }
}

#[cfg(test)]
#[path = "minimize_tests.rs"]
mod tests;
