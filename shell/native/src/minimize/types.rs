#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CapturePurpose {
    BeforeMinimize,
    BeforeUnload,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaitReason {
    Minimized,
    Occluded,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MinimizePhase {
    Active,
    Retained,
    Capturing { seq: u64, purpose: CapturePurpose },
    Waiting { seq: u64, reason: WaitReason },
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
    OsOccluded,
    OsVisible,
    OcclusionRecheck,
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
    UnloadNow,
    CancelUnload,
    StoreLate,
    Discard,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnloadDecision {
    UnloadNow,
    CaptureThenUnload(u64),
    RestoreVisible,
    Ignore,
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
