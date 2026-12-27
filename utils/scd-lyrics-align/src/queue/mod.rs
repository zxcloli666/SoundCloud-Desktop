mod run;
mod source;
mod state;

use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use sc_app::{Event, Slice, Store};
use sc_auth::Auth;
use sc_cache::Cache;
use sc_local::Local;
use sc_lyrics::Lyrics;
use scd_settings::DesktopSettingsHandle;
use tokio::sync::Notify;

use crate::auto::{AutoDecision, AutoWatcher, HIGH_LOAD_POLL};
use crate::models::ModelManager;
use crate::ort_bridge::SessionCache;
use crate::types::{
    LyricsAlignAutoPausedReason, LyricsAlignErrorKind, LyricsAlignJobsView, LyricsAlignLoad,
    LyricsAlignNotice, LyricsAlignPhase,
};

use state::{QueueState, RunOutcome, RunningJob};

const IDLE_CHECK: Duration = Duration::from_secs(30);

pub struct Coordinator {
    state: Mutex<QueueState>,
    pub(super) auto: Mutex<AutoWatcher>,
    wake: Notify,
    pub(super) models: Arc<ModelManager>,
    pub(super) sessions: Arc<SessionCache>,
    slice: Slice<LyricsAlignJobsView>,
    pub(super) notice: Event<LyricsAlignNotice>,
    pub(super) store: Store,
    pub(super) auth: Auth,
    pub(super) cache: Cache,
    pub(super) local: Local,
    pub(super) lyrics: Lyrics,
    desktop: DesktopSettingsHandle,
}

impl Coordinator {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        models: Arc<ModelManager>,
        sessions: Arc<SessionCache>,
        slice: Slice<LyricsAlignJobsView>,
        notice: Event<LyricsAlignNotice>,
        store: Store,
        auth: Auth,
        cache: Cache,
        local: Local,
        lyrics: Lyrics,
        desktop: DesktopSettingsHandle,
    ) -> Arc<Self> {
        Arc::new(Self {
            state: Mutex::new(QueueState::default()),
            auto: Mutex::new(AutoWatcher::new()),
            wake: Notify::new(),
            models,
            sessions,
            slice,
            notice,
            store,
            auth,
            cache,
            local,
            lyrics,
            desktop,
        })
    }

    pub fn enqueue_manual(&self, urn: String) {
        if urn.trim().is_empty() {
            return;
        }
        self.auto
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clear_failed_urn(&urn);
        let view = self
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .enqueue_manual(urn);
        if let Some(view) = view {
            self.slice.set_if_changed(view);
            self.wake.notify_one();
        }
    }

    pub fn cancel(&self, urn: Option<String>) {
        let view = self
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .cancel(urn);
        self.slice.set_if_changed(view);
        self.wake.notify_one();
    }

    pub fn observe(&self, urn: Option<String>) {
        let mut g = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        let clean = urn.filter(|u| !u.is_empty());
        if g.observed_urn == clean {
            return;
        }
        g.observed_urn = clean;
        drop(g);
        self.wake.notify_one();
    }

    pub fn notify(&self) {
        self.wake.notify_one();
    }

    pub fn shutdown(&self) {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .shutdown();
        self.sessions.clear();
        self.wake.notify_one();
    }

    pub async fn run(self: Arc<Self>) {
        loop {
            let (stopped, manual, observed) = {
                let mut g = self.state.lock().unwrap_or_else(PoisonError::into_inner);
                if g.stopped {
                    (true, None, None)
                } else if let Some(urn) = g.manual_queue.pop_front() {
                    (false, Some(urn), None)
                } else {
                    (false, None, g.observed_urn.clone())
                }
            };
            if stopped {
                return;
            }
            if let Some(urn) = manual {
                self.run_one(urn, false, None).await;
                continue;
            }
            let decision = self
                .auto
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .evaluate(
                    &self.store,
                    &self.desktop,
                    &self.models,
                    &self.auth,
                    &self.cache,
                    observed.as_deref(),
                );
            match decision {
                AutoDecision::Run(candidate) => {
                    self.set_auto_pause(None, None, None);
                    let outcome = self
                        .run_one(candidate.urn, true, Some(candidate.plain_hash))
                        .await;
                    if outcome == RunOutcome::YieldedHighLoad {
                        self.wait_or_wake(HIGH_LOAD_POLL).await;
                    } else {
                        self.auto
                            .lock()
                            .unwrap_or_else(PoisonError::into_inner)
                            .note_finished();
                    }
                }
                AutoDecision::Paused {
                    urn,
                    reason,
                    load,
                    wait,
                } => {
                    self.set_auto_pause(Some(reason), Some(urn), load);
                    self.wait_or_wake(wait).await;
                }
                AutoDecision::WaitingCalm { wait } => {
                    self.set_auto_pause(None, None, None);
                    self.wait_or_wake(wait).await;
                }
                AutoDecision::None => {
                    self.set_auto_pause(None, None, None);
                    self.sessions.unload_if_idle();
                    self.wait_or_wake(IDLE_CHECK).await;
                }
            }
        }
    }

    async fn wait_or_wake(&self, delay: Duration) {
        tokio::select! {
            _ = self.wake.notified() => {}
            _ = tokio::time::sleep(delay) => {}
        }
    }

    pub(super) fn set_auto_pause(
        &self,
        reason: Option<LyricsAlignAutoPausedReason>,
        urn: Option<String>,
        load: Option<LyricsAlignLoad>,
    ) {
        let view = self
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .set_auto_pause(reason, urn, load);
        if let Some(view) = view {
            self.slice.set_if_changed(view);
        }
    }

    pub(super) fn set_active(&self, job: Option<RunningJob>) {
        let view = {
            let mut g = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            g.active = job;
            g.snapshot()
        };
        self.slice.set_if_changed(view);
    }

    pub(super) fn update_progress(&self, phase: LyricsAlignPhase, percent: u8) {
        let view = self
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .update_progress(phase, percent);
        if let Some(view) = view {
            self.slice.set_if_changed(view);
        }
    }

    pub(super) fn fail_job(
        &self,
        urn: &str,
        kind: LyricsAlignErrorKind,
        auto: bool,
        plain_hash: Option<[u8; 32]>,
    ) {
        if auto && let Some(hash) = plain_hash {
            self.auto
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .note_failed(urn.to_owned(), hash);
        }
        let view = self
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .mark_failed(urn, kind, auto);
        self.slice.set_if_changed(view);
        self.notice.emit(&LyricsAlignNotice::Failed {
            urn: urn.to_owned(),
            error: kind,
            auto,
        });
    }
}
