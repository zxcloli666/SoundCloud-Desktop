use std::time::Duration;

use serde::{Deserialize, Serialize};
use tokio::time::Instant;
use ts_rs::TS;

const RECOVERED_COOLDOWN: Duration = Duration::from_secs(5);
const RETRY_STEP: Duration = Duration::from_secs(2);
const RETRY_MAX: Duration = Duration::from_secs(30);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum RecoveryPhase {
    #[default]
    Idle,
    Silent,
    Modal,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum RecoveryReason {
    #[default]
    Session,
    Writes,
    Reads,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum RenewFailure {
    Dead,
    Transient,
}

#[derive(Debug, Default)]
pub(crate) struct Recovery {
    pub phase: RecoveryPhase,
    pub reason: RecoveryReason,
    pub busy: bool,
    pub failure: Option<RenewFailure>,
    pub oauth_active: bool,
    in_flight: bool,
    generation: u64,
    cancelled: Option<u64>,
    attempts: u32,
    recovered_at: Option<Instant>,
    last_success: Option<Instant>,
}

impl Recovery {
    pub(crate) fn should_start(&self, now: Instant) -> bool {
        let asked = self.phase == RecoveryPhase::Modal
            && self.reason != RecoveryReason::Session
            && !self.oauth_active;
        if self.in_flight || (self.phase != RecoveryPhase::Idle && !asked) {
            return false;
        }
        self.recovered_at
            .is_none_or(|at| now.saturating_duration_since(at) >= RECOVERED_COOLDOWN)
    }

    pub(crate) fn begin(&mut self, manual: bool) -> Option<u64> {
        if self.in_flight {
            return None;
        }
        self.in_flight = true;
        self.generation += 1;
        if manual {
            self.attempts = 0;
            self.failure = None;
            self.busy = true;
        } else {
            self.move_to(
                RecoveryPhase::Silent,
                RecoveryReason::Session,
                "renew started",
            );
        }
        Some(self.generation)
    }

    pub(crate) fn succeeded(&mut self, now: Instant) {
        self.in_flight = false;
        self.attempts = 0;
        tracing::info!("[Recovery] renew worked, the session is alive");
        self.mark_recovered(now);
    }

    pub(crate) fn failed(&mut self, generation: u64, manual: bool, dead: bool) -> Option<Duration> {
        self.in_flight = false;
        if self.cancelled == Some(generation) {
            tracing::info!("[Recovery] verdict dropped: an authorized request got through");
            return None;
        }
        self.busy = false;
        if manual {
            self.failure = Some(if dead {
                RenewFailure::Dead
            } else {
                RenewFailure::Transient
            });
        }
        if dead {
            self.attempts = 0;
            self.move_to(
                RecoveryPhase::Modal,
                RecoveryReason::Session,
                "refresh refused the session",
            );
            return None;
        }
        if manual {
            return None;
        }
        self.attempts += 1;
        self.move_to(
            RecoveryPhase::Idle,
            RecoveryReason::Session,
            "host unreachable, retry later",
        );
        Some((RETRY_STEP * self.attempts).min(RETRY_MAX))
    }

    pub(crate) fn retry_due(&self, scheduled_at: Instant) -> bool {
        self.last_success.is_none_or(|at| at <= scheduled_at)
    }

    pub(crate) fn note_success(&mut self, now: Instant) -> bool {
        self.last_success = Some(now);
        self.attempts = 0;
        if self.phase == RecoveryPhase::Idle
            || self.busy
            || self.oauth_active
            || self.reason != RecoveryReason::Session
        {
            return false;
        }
        self.cancelled = Some(self.generation);
        self.mark_recovered(now);
        true
    }

    pub(crate) fn ask(&mut self, reason: RecoveryReason) -> bool {
        if self.phase != RecoveryPhase::Idle {
            return false;
        }
        self.move_to(RecoveryPhase::Modal, reason, "the server needs a new login");
        true
    }

    pub(crate) fn reset(&mut self) {
        self.phase = RecoveryPhase::Idle;
        self.reason = RecoveryReason::Session;
        self.busy = false;
        self.failure = None;
    }

    pub(crate) fn forget(&mut self) {
        *self = Self {
            generation: self.generation,
            ..Self::default()
        };
    }

    pub(crate) fn mark_recovered(&mut self, now: Instant) {
        self.reset();
        self.recovered_at = Some(now);
    }

    fn move_to(&mut self, phase: RecoveryPhase, reason: RecoveryReason, why: &str) {
        tracing::info!("[Recovery] {:?} -> {phase:?} ({why})", self.phase);
        self.phase = phase;
        self.reason = reason;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn after(start: Instant, millis: u64) -> Instant {
        start + Duration::from_millis(millis)
    }

    #[test]
    fn a_silent_renew_runs_once_and_waits_out_the_cooldown_after_success() {
        let start = Instant::now();
        let mut recovery = Recovery::default();
        assert!(recovery.should_start(start));
        assert_eq!(recovery.begin(false), Some(1));
        assert_eq!(recovery.phase, RecoveryPhase::Silent);
        assert!(!recovery.should_start(start));
        assert_eq!(recovery.begin(false), None);

        recovery.succeeded(start);
        assert_eq!(recovery.phase, RecoveryPhase::Idle);
        assert!(!recovery.should_start(after(start, 4_999)));
        assert!(recovery.should_start(after(start, 5_000)));
    }

    #[test]
    fn transient_failures_wait_longer_each_time_up_to_thirty_seconds() {
        let mut recovery = Recovery::default();
        let mut delays = Vec::new();
        for _ in 0..17 {
            let generation = recovery.begin(false).unwrap();
            delays.push(recovery.failed(generation, false, false).unwrap().as_secs());
            assert_eq!(recovery.phase, RecoveryPhase::Idle);
        }
        assert_eq!(&delays[..4], [2, 4, 6, 8]);
        assert_eq!(delays[14], 30);
        assert_eq!(delays[16], 30);
    }

    #[test]
    fn a_dead_refresh_opens_the_modal_and_stops_silent_renews() {
        let start = Instant::now();
        let mut recovery = Recovery::default();
        let generation = recovery.begin(false).unwrap();
        assert_eq!(recovery.failed(generation, false, true), None);
        assert_eq!(recovery.phase, RecoveryPhase::Modal);
        assert_eq!(recovery.reason, RecoveryReason::Session);
        assert_eq!(recovery.failure, None);
        assert!(!recovery.should_start(after(start, 60_000)));
    }

    #[test]
    fn a_manual_renew_keeps_the_modal_and_says_why_it_failed() {
        let mut recovery = Recovery::default();
        let generation = recovery.begin(false).unwrap();
        recovery.failed(generation, false, true);

        let generation = recovery.begin(true).unwrap();
        assert!(recovery.busy);
        assert_eq!(recovery.failed(generation, true, false), None);
        assert!(!recovery.busy);
        assert_eq!(recovery.failure, Some(RenewFailure::Transient));
        assert_eq!(recovery.phase, RecoveryPhase::Modal);

        let generation = recovery.begin(true).unwrap();
        assert_eq!(recovery.failure, None);
        recovery.failed(generation, true, true);
        assert_eq!(recovery.failure, Some(RenewFailure::Dead));
    }

    #[test]
    fn an_authorized_success_during_a_renew_drops_its_failure() {
        let start = Instant::now();
        let mut recovery = Recovery::default();
        let generation = recovery.begin(false).unwrap();
        assert!(recovery.note_success(start));
        assert_eq!(recovery.phase, RecoveryPhase::Idle);
        assert_eq!(recovery.failed(generation, false, true), None);
        assert_eq!(recovery.phase, RecoveryPhase::Idle);
        assert!(!recovery.note_success(start));
    }

    #[test]
    fn a_success_during_the_pause_skips_the_retry() {
        let start = Instant::now();
        let mut recovery = Recovery::default();
        let generation = recovery.begin(false).unwrap();
        recovery.failed(generation, false, false);
        assert!(recovery.retry_due(start));
        recovery.note_success(after(start, 1));
        assert!(!recovery.retry_due(start));
        assert!(recovery.retry_due(after(start, 2)));
    }

    #[test]
    fn an_asked_modal_lets_a_silent_renew_start_unless_oauth_runs() {
        let start = Instant::now();
        let mut recovery = Recovery::default();
        assert!(recovery.ask(RecoveryReason::Writes));
        assert!(!recovery.ask(RecoveryReason::Reads));
        assert_eq!(recovery.reason, RecoveryReason::Writes);
        assert!(!recovery.note_success(start));
        assert_eq!(recovery.phase, RecoveryPhase::Modal);
        assert!(recovery.should_start(start));
        recovery.oauth_active = true;
        assert!(!recovery.should_start(start));
    }

    #[test]
    fn forgetting_ends_a_renew_in_flight() {
        let start = Instant::now();
        let mut recovery = Recovery::default();
        recovery.begin(false);
        recovery.forget();
        assert_eq!(recovery.phase, RecoveryPhase::Idle);
        assert!(recovery.should_start(start));
        assert_eq!(recovery.begin(false), Some(2));
    }
}
