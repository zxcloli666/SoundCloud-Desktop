use std::sync::Arc;
use std::time::Duration;

use sc_api::{ApiError, Call};
use sc_model::UserProfile;

use crate::auth::Auth;
use crate::premium::Check;

pub(crate) const ME_PATH: &str = "/me";

const RETRIES: [Duration; 3] = [
    Duration::from_secs(5),
    Duration::from_secs(15),
    Duration::from_secs(60),
];

impl Auth {
    pub(crate) fn load(&self, generation: u64) {
        self.check_premium(generation, Check::Boot);
        let weak = Arc::downgrade(&self.0);
        let api = self.0.api.clone();
        let task = self.0.runtime.spawn(async move {
            for attempt in 0.. {
                if weak.strong_count() == 0 {
                    return;
                }
                let answer = api.call::<UserProfile>(Call::get(ME_PATH)).await;
                let wait = {
                    let Some(inner) = weak.upgrade() else {
                        return;
                    };
                    Auth(inner).apply_user_answer(generation, attempt, answer)
                };
                let Some(wait) = wait else {
                    if let Some(inner) = weak.upgrade() {
                        Auth(inner).clear_loading(generation);
                    }
                    return;
                };
                tokio::time::sleep(wait).await;
            }
        });
        let mut state = self.state();
        if state.generation == generation && !task.is_finished() {
            state.loading = Some(task.abort_handle());
        }
    }

    pub(crate) fn ensure_user(&self) {
        if !self.logged_in() {
            return;
        }
        let generation = {
            let mut state = self.state();
            if state.user.is_some() {
                return;
            }
            if state
                .loading
                .as_ref()
                .is_some_and(|handle| !handle.is_finished())
            {
                return;
            }
            state.loading = None;
            state.generation
        };
        self.load(generation);
    }

    fn clear_loading(&self, generation: u64) {
        let mut state = self.state();
        if state.generation == generation {
            state.loading = None;
        }
    }

    fn apply_user_answer(
        &self,
        generation: u64,
        attempt: usize,
        answer: Result<UserProfile, ApiError>,
    ) -> Option<Duration> {
        if !self.current(generation) {
            return None;
        }
        let error = match answer {
            Ok(user) => {
                self.accept_user(user);
                return None;
            }
            Err(error) => error,
        };
        match error.status() {
            Some(status) if status >= 500 => {
                self.settle_session(generation);
                RETRIES.get(attempt).copied()
            }
            Some(401) => None,
            Some(_) => {
                self.settle_session(generation);
                if broken_session(&error) {
                    tracing::warn!("[Auth] /me refused the session: {error}");
                    self.note_gap();
                }
                None
            }
            None => {
                tracing::warn!("[Auth] keeping the local session after /me failed: {error}");
                self.settle_session(generation);
                RETRIES.get(attempt).copied()
            }
        }
    }

    fn settle_session(&self, generation: u64) {
        {
            let mut state = self.state();
            if state.generation != generation || state.validated {
                return;
            }
            state.validated = true;
        }
        self.publish();
    }

    pub(crate) fn accept_user(&self, user: UserProfile) {
        {
            let mut state = self.state();
            state.user = Some(user);
            state.validated = true;
        }
        self.publish();
    }
}

fn broken_session(error: &ApiError) -> bool {
    !error.rate_limited() && !error.quiet()
}
