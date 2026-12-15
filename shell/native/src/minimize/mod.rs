mod machine;
mod occlusion;
mod types;

use std::time::Duration;

pub const MINIMIZE_UNLOAD_DELAY: Duration = Duration::from_secs(30);
pub const SNAPSHOT_CAPTURE_TIMEOUT: Duration = Duration::from_millis(300);
pub const RESTORE_SWAP_FALLBACK: Duration = Duration::from_secs(10);

pub use self::machine::MinimizeMachine;
pub use self::types::{
    CaptureOutcome, CapturePurpose, MinimizeDecision, MinimizeEvent, MinimizePhase,
    RestoreDecision, UnloadDecision, WaitReason,
};

#[cfg(test)]
mod tests_minimize;
#[cfg(test)]
mod tests_occlusion;
