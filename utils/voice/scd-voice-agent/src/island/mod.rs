mod view;

use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use sc_app::Slice;
use tokio::runtime::Handle;
use tokio::task::AbortHandle;

pub use view::*;

use crate::handle::Clock;
use crate::history::VoiceSource;
use crate::live::VoicePhase;
use crate::shown::Shown;

pub type Cancel = Arc<dyn Fn() + Send + Sync>;

#[derive(Default)]
struct Inner {
    phase: Option<VoicePhase>,
    following: bool,
    previewing: bool,
    held: bool,
    version: u64,
    spoken: Option<u64>,
    timer: Option<AbortHandle>,
}

#[derive(Clone)]
pub struct Island {
    slice: Shown<VoiceIsland>,
    inner: Arc<Mutex<Inner>>,
    rt: Handle,
    clock: Clock,
    cancel: Cancel,
}

fn stops_engine(view: &VoiceIslandView) -> bool {
    matches!(
        view,
        VoiceIslandView::Asking { .. }
            | VoiceIslandView::Listening { .. }
            | VoiceIslandView::Thinking
            | VoiceIslandView::Speaking
            | VoiceIslandView::Chat { .. }
    )
}

fn stays_idle(view: &VoiceIslandView) -> bool {
    matches!(
        view,
        VoiceIslandView::Done { .. }
            | VoiceIslandView::NotFound { .. }
            | VoiceIslandView::Failed { .. }
            | VoiceIslandView::Error { .. }
            | VoiceIslandView::Asking { .. }
            | VoiceIslandView::Chat { .. }
    )
}

impl Island {
    pub fn new(slice: Slice<VoiceIsland>, rt: Handle, clock: Clock, cancel: Cancel) -> Self {
        Self {
            slice: Shown::new(slice),
            inner: Arc::default(),
            rt,
            clock,
            cancel,
        }
    }

    pub fn view(&self) -> VoiceIslandView {
        self.slice.get().view
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn set(&self, view: VoiceIslandView) {
        {
            let mut inner = self.lock();
            if view == VoiceIslandView::Hidden {
                inner.held = false;
            }
            inner.version += 1;
        }
        self.slice.change(|island| {
            island.view = view;
        });
        self.arm();
    }

    pub fn hide(&self) {
        self.set(VoiceIslandView::Hidden);
    }

    pub fn hold(&self, on: bool) {
        self.lock().held = on;
        self.arm();
    }

    pub fn close(&self) {
        let (view, phase) = (self.view(), self.lock().phase);
        let hears_anew = phase == Some(VoicePhase::Listening)
            && !matches!(view, VoiceIslandView::Listening { .. });
        if stops_engine(&view) && !hears_anew {
            (self.cancel)();
        }
        self.hide();
    }

    pub fn state(
        &self,
        phase: VoicePhase,
        source: Option<VoiceSource>,
        follow: bool,
        previewing: bool,
    ) {
        let following = phase == VoicePhase::Listening && follow;
        {
            let mut inner = self.lock();
            inner.phase = Some(phase);
            inner.following = following;
            inner.previewing = previewing;
            if phase == VoicePhase::Speaking {
                inner.spoken = Some(inner.version);
            }
        }
        let view = self.view();
        let next = match (phase, &view) {
            (VoicePhase::Listening, VoiceIslandView::Chat { .. }) if following => None,
            (VoicePhase::Listening, _) => Some(VoiceIslandView::Listening { source }),
            (VoicePhase::Thinking, VoiceIslandView::Listening { .. }) => {
                Some(VoiceIslandView::Thinking)
            }
            (VoicePhase::Speaking, VoiceIslandView::Hidden) if !previewing => {
                Some(VoiceIslandView::Speaking)
            }
            (VoicePhase::Idle, view) if !stays_idle(view) => Some(VoiceIslandView::Hidden),
            _ => None,
        };
        match next {
            Some(next) => self.set(next),
            None => self.arm(),
        }
    }

    pub fn failed(&self, code: &str) {
        match self.view() {
            VoiceIslandView::Chat {
                id,
                heard,
                phase,
                undo,
                chars,
                ..
            } if code == "tts_failed" => self.set(VoiceIslandView::Chat {
                id,
                heard,
                phase,
                undo,
                voice_lost: true,
                chars,
            }),
            _ => self.set(VoiceIslandView::Error {
                code: code.to_owned(),
            }),
        }
    }

    fn arm(&self) {
        let view = self.view();
        let (version, wait) = {
            let mut inner = self.lock();
            if let Some(timer) = inner.timer.take() {
                timer.abort();
            }
            let spoken = inner.spoken == Some(inner.version);
            let coming = inner.phase == Some(VoicePhase::Thinking)
                && matches!(
                    &view,
                    VoiceIslandView::Chat {
                        phase: VoiceChatPhase::Done,
                        ..
                    }
                )
                && !inner.previewing;
            let speaking = inner.phase == Some(VoicePhase::Speaking);
            let wait = view::hide_after(&view, spoken, inner.following)
                .filter(|_| !(inner.held || speaking || coming));
            (inner.version, wait)
        };
        let hide_at = wait.map(|wait| (self.clock)() + wait as i64);
        let held = self.lock().held;
        self.slice.change(|island| {
            island.hide_at = hide_at;
            island.held = held;
        });
        let Some(wait) = wait else {
            return;
        };
        let island = self.clone();
        let task = self.rt.spawn(async move {
            tokio::time::sleep(Duration::from_millis(wait)).await;
            if island.lock().version != version {
                return;
            }
            if matches!(island.view(), VoiceIslandView::Asking { .. }) {
                island.close();
            } else {
                island.hide();
            }
        });
        self.lock().timer = Some(task.abort_handle());
    }

    pub fn shutdown(&self) {
        if let Some(timer) = self.lock().timer.take() {
            timer.abort();
        }
    }
}
