use std::sync::{Arc, Condvar, Mutex};
use std::time::Instant;

use tao::event_loop::EventLoopProxy;

use crate::types::SurfaceEvent;

#[derive(Default)]
struct State {
    deadline: Option<Instant>,
    stop: bool,
}

#[allow(dead_code)]
pub(crate) struct TimerPacer {
    shared: Arc<(Mutex<State>, Condvar)>,
}

#[allow(dead_code)]
impl TimerPacer {
    pub(crate) fn new(proxy: EventLoopProxy<SurfaceEvent>) -> Self {
        let shared = Arc::new((Mutex::new(State::default()), Condvar::new()));
        let bg = Arc::clone(&shared);
        let _ = std::thread::Builder::new()
            .name("scd-surface-pacer".into())
            .spawn(move || run_pacer_loop(&bg, proxy));
        Self { shared }
    }

    pub(crate) fn set_deadline(&self, next: Option<Instant>) {
        let (lock, cv) = &*self.shared;
        if let Ok(mut guard) = lock.lock()
            && guard.deadline != next
        {
            guard.deadline = next;
            cv.notify_one();
        }
    }
}

impl Drop for TimerPacer {
    fn drop(&mut self) {
        let (lock, cv) = &*self.shared;
        if let Ok(mut guard) = lock.lock() {
            guard.stop = true;
            guard.deadline = None;
            cv.notify_one();
        }
    }
}

#[allow(dead_code)]
fn run_pacer_loop(shared: &(Mutex<State>, Condvar), proxy: EventLoopProxy<SurfaceEvent>) {
    let (lock, cv) = shared;
    let mut guard = match lock.lock() {
        Ok(g) => g,
        Err(_) => return,
    };
    loop {
        if guard.stop {
            break;
        }
        let Some(target) = guard.deadline else {
            guard = match cv.wait(guard) {
                Ok(g) => g,
                Err(_) => break,
            };
            continue;
        };
        let now = Instant::now();
        if now >= target {
            guard.deadline = None;
            drop(guard);
            if proxy.send_event(SurfaceEvent::FrameTick).is_err() {
                break;
            }
            guard = match lock.lock() {
                Ok(g) => g,
                Err(_) => break,
            };
            continue;
        }
        let wait = target.saturating_duration_since(now);
        let res = cv.wait_timeout(guard, wait);
        guard = match res {
            Ok((g, _)) => g,
            Err(_) => break,
        };
    }
}
