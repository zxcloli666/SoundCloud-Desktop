use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Weak};

#[derive(Default)]
pub(super) struct Pending {
    generation: u64,
    active: Weak<AtomicBool>,
}

impl Pending {
    pub(super) fn begin(&mut self, generation: u64) -> Option<Arc<AtomicBool>> {
        if self.generation > generation && self.active.strong_count() > 0 {
            return None;
        }
        self.cancel(0);
        let active = Arc::new(AtomicBool::new(true));
        self.active = Arc::downgrade(&active);
        self.generation = generation;
        Some(active)
    }

    pub(super) fn cancel(&mut self, generation: u64) {
        if generation == 0 || generation == self.generation {
            if let Some(active) = self.active.upgrade() {
                active.store(false, Ordering::Release);
            }
            self.active = Weak::new();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_matching_stop_or_newer_request_interrupts_analysis() {
        let mut pending = Pending::default();
        let first = pending.begin(2).unwrap();
        assert!(pending.begin(1).is_none());
        let next = pending.begin(3).unwrap();
        assert!(!first.load(Ordering::Acquire));
        pending.cancel(2);
        assert!(next.load(Ordering::Acquire));
        pending.cancel(3);
        assert!(!next.load(Ordering::Acquire));
    }
}
