use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use scd_media_keys::{HeadsetHook, HeadsetKey, Replay};
use tokio::runtime::Handle;
use tokio::time::Instant;
use voice_engine::{
    Command, Headset, LEARN_FOR, Learned, Learner, Presses, Signal, Source, WINDOW,
};

use super::link::Link;
use crate::live::VoiceHeadsetLearn;
use crate::types::VoiceHeadsetGesture;

const SETTLE_SLACK: Duration = Duration::from_millis(60);

#[derive(Default)]
struct Inner {
    presses: Presses,
    learner: Option<Learner>,
    learning: u64,
    pending: u8,
    held: Option<HeadsetKey>,
    round: u64,
}

pub struct Gestures {
    link: Arc<Link>,
    rt: Handle,
    inner: Mutex<Inner>,
}

fn now() -> std::time::Instant {
    Instant::now().into_std()
}

fn gesture(headset: Headset) -> VoiceHeadsetGesture {
    match headset {
        Headset::Off => VoiceHeadsetGesture::Off,
        Headset::Double => VoiceHeadsetGesture::Double,
        Headset::Triple => VoiceHeadsetGesture::Triple,
        Headset::Next => VoiceHeadsetGesture::Next,
        Headset::Previous => VoiceHeadsetGesture::Previous,
    }
}

impl Gestures {
    pub fn new(link: Arc<Link>, rt: Handle) -> Arc<Self> {
        Arc::new(Self {
            link,
            rt,
            inner: Mutex::new(Inner::default()),
        })
    }

    fn inner(&self) -> std::sync::MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn learn(self: &Arc<Self>, on: bool) {
        let mut inner = self.inner();
        inner.learning += 1;
        let round = inner.learning;
        let slices = &self.link.slices;
        if !on {
            inner.learner = None;
            slices.activation.change(|a| a.headset_learn = None);
            return;
        }
        inner.learner = Some(Learner::new(now()));
        let until = self.link.voice.now() + LEARN_FOR.as_millis() as i64;
        slices.activation.change(|a| {
            a.headset_bound = None;
            a.headset_learn = Some(VoiceHeadsetLearn { until, saw: None });
        });
        let this = Arc::downgrade(self);
        self.rt.spawn(async move {
            tokio::time::sleep(LEARN_FOR).await;
            let Some(this) = this.upgrade() else {
                return;
            };
            let mut inner = this.inner();
            if inner.learning == round && inner.learner.take().is_some() {
                this.link
                    .slices
                    .activation
                    .change(|a| a.headset_learn = None);
            }
        });
    }

    fn learned(&self, inner: &mut Inner, learned: Learned) {
        let slices = &self.link.slices;
        match learned {
            Learned::Bound(headset) => {
                inner.learner = None;
                self.link.voice.bind_headset(gesture(headset));
                slices.activation.change(|a| {
                    a.headset_learn = None;
                    a.headset_bound = Some(gesture(headset));
                });
            }
            Learned::Single => {
                slices.activation.change(|a| {
                    if let Some(learn) = a.headset_learn.as_mut() {
                        learn.saw = Some(learned.name().to_owned());
                    }
                });
            }
        }
    }

    fn learning(self: &Arc<Self>, signal: Signal) -> bool {
        let mut inner = self.inner();
        let at = now();
        let Some(learner) = inner.learner.as_mut().filter(|learner| learner.live(at)) else {
            return false;
        };
        match learner.push(signal, at) {
            Some(learned) => self.learned(&mut inner, learned),
            None => {
                let this = Arc::downgrade(self);
                self.rt.spawn(async move {
                    tokio::time::sleep(WINDOW + SETTLE_SLACK).await;
                    let Some(this) = this.upgrade() else {
                        return;
                    };
                    let mut inner = this.inner();
                    let settled = inner
                        .learner
                        .as_mut()
                        .and_then(|learner| learner.settle(now()));
                    if let Some(learned) = settled {
                        this.learned(&mut inner, learned);
                    }
                });
            }
        }
        true
    }

    fn pressed(self: &Arc<Self>, key: HeadsetKey, need: u8, replay: &Replay) {
        let mut inner = self.inner();
        inner.round += 1;
        let round = inner.round;
        match inner.presses.press(need, now()) {
            voice_engine::Press::Gesture => {
                inner.pending = 0;
                inner.held = None;
                self.link.send(Command::Start(Source::Headset));
            }
            press => {
                inner.pending = if press == voice_engine::Press::First {
                    1
                } else {
                    inner.pending + 1
                };
                inner.held = Some(key);
                let this = Arc::downgrade(self);
                let replay = replay.clone();
                self.rt.spawn(async move {
                    tokio::time::sleep(WINDOW + SETTLE_SLACK).await;
                    let Some(this) = this.upgrade() else {
                        return;
                    };
                    let (held, count) = {
                        let mut inner = this.inner();
                        if inner.round != round {
                            return;
                        }
                        (inner.held.take(), std::mem::take(&mut inner.pending))
                    };
                    if let Some(held) = held {
                        for _ in 0..count {
                            replay(held);
                        }
                    }
                });
            }
        }
    }
}

pub struct Hook(pub Arc<Gestures>);

impl HeadsetHook for Hook {
    fn key(&self, key: HeadsetKey, replay: &Replay) -> bool {
        let this = &self.0;
        let signal = match key {
            HeadsetKey::Next => Signal::Next,
            HeadsetKey::Previous => Signal::Previous,
            HeadsetKey::Play | HeadsetKey::Pause | HeadsetKey::Toggle => Signal::Toggle,
        };
        if this.learning(signal) {
            return true;
        }
        let headset = if this.link.active() {
            this.link.engine_config().activation.headset
        } else {
            Headset::Off
        };
        if signal == Signal::Toggle {
            let need = headset.presses();
            if need == 0 {
                return false;
            }
            this.pressed(key, need, replay);
            return true;
        }
        if headset.calls_on(signal) {
            this.link.send(Command::Start(Source::Headset));
            return true;
        }
        false
    }
}
