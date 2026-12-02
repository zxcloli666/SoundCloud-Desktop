use std::sync::{Arc, Mutex, PoisonError};

use crate::types::MediaKeyEvent;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeadsetKey {
    Play,
    Pause,
    Toggle,
    Next,
    Previous,
}

pub type Replay = Arc<dyn Fn(HeadsetKey) + Send + Sync>;

pub trait HeadsetHook: Send + Sync {
    fn key(&self, key: HeadsetKey, replay: &Replay) -> bool;
}

pub(crate) type HookSlot = Arc<Mutex<Option<Arc<dyn HeadsetHook>>>>;

impl HeadsetKey {
    pub(crate) fn of(event: MediaKeyEvent) -> Option<Self> {
        match event {
            MediaKeyEvent::Play => Some(Self::Play),
            MediaKeyEvent::Pause => Some(Self::Pause),
            MediaKeyEvent::Toggle => Some(Self::Toggle),
            MediaKeyEvent::Next => Some(Self::Next),
            MediaKeyEvent::Previous => Some(Self::Previous),
            _ => None,
        }
    }

    pub(crate) fn event(self) -> MediaKeyEvent {
        match self {
            Self::Play => MediaKeyEvent::Play,
            Self::Pause => MediaKeyEvent::Pause,
            Self::Toggle => MediaKeyEvent::Toggle,
            Self::Next => MediaKeyEvent::Next,
            Self::Previous => MediaKeyEvent::Previous,
        }
    }
}

pub(crate) fn current(slot: &HookSlot) -> Option<Arc<dyn HeadsetHook>> {
    slot.lock().unwrap_or_else(PoisonError::into_inner).clone()
}
