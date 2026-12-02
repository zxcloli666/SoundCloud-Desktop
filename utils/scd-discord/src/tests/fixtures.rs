use std::sync::{Arc, Mutex, PoisonError};

use sc_i18n::Lang;
use scd_settings::{DiscordRpcMode, DiscordRpcStatus};

use crate::activity::Activity;
use crate::driver::{DriverError, PresenceDriver};
use crate::input::{Input, Prefs, TrackInfo};

pub(super) const NOW_MS: i64 = 1_800_000_000_000;

pub(super) fn prefs() -> Prefs {
    Prefs {
        enabled: true,
        mode: DiscordRpcMode::Track,
        status: DiscordRpcStatus::Track,
        button: true,
        hide_paused: false,
        lyrics: false,
    }
}

pub(super) fn track() -> TrackInfo {
    TrackInfo {
        title: "AMG CRUSH".to_owned(),
        artist: "CODE80".to_owned(),
        artwork: Some("https://i1.sndcdn.com/artworks-abc-large.jpg".to_owned()),
        url: Some("https://soundcloud.com/code80/amg-crush?in=x".to_owned()),
        duration_ms: 120_000,
    }
}

pub(super) fn input() -> Input {
    Input {
        prefs: prefs(),
        lang: Lang::En,
        track: Some(track()),
        playing: true,
        rate: 1.0,
        pos: 30.0,
        at_ms: NOW_MS,
        lyric: None,
        party: None,
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(super) enum Call {
    Connect,
    Set(Box<Activity>),
    Clear,
    Close,
}

#[derive(Default)]
struct Script {
    calls: Vec<Call>,
    offline: bool,
    broken: bool,
}

#[derive(Clone, Default)]
pub(super) struct Scripted {
    script: Arc<Mutex<Script>>,
}

impl Scripted {
    fn lock(&self) -> std::sync::MutexGuard<'_, Script> {
        self.script.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn offline(&self, offline: bool) {
        self.lock().offline = offline;
    }

    pub(super) fn break_link(&self) {
        self.lock().broken = true;
    }

    pub(super) fn calls(&self) -> Vec<Call> {
        self.lock().calls.clone()
    }

    pub(super) fn take(&self) -> Vec<Call> {
        std::mem::take(&mut self.lock().calls)
    }

    pub(super) fn shown(&self) -> Vec<Activity> {
        self.calls()
            .into_iter()
            .filter_map(|call| match call {
                Call::Set(activity) => Some(*activity),
                _ => None,
            })
            .collect()
    }

    pub(super) fn count(&self, wanted: &Call) -> usize {
        self.calls().iter().filter(|call| *call == wanted).count()
    }
}

impl PresenceDriver for Scripted {
    fn connect(&mut self) -> Result<(), DriverError> {
        let mut script = self.lock();
        script.calls.push(Call::Connect);
        if script.offline {
            return Err(DriverError::NotRunning);
        }
        script.broken = false;
        Ok(())
    }

    fn set(&mut self, activity: &Activity) -> Result<(), DriverError> {
        let mut script = self.lock();
        if script.broken {
            return Err(DriverError::Failed("broken pipe".to_owned()));
        }
        script.calls.push(Call::Set(Box::new(activity.clone())));
        Ok(())
    }

    fn clear(&mut self) -> Result<(), DriverError> {
        let mut script = self.lock();
        if script.broken {
            return Err(DriverError::Failed("broken pipe".to_owned()));
        }
        script.calls.push(Call::Clear);
        Ok(())
    }

    fn close(&mut self) {
        self.lock().calls.push(Call::Close);
    }
}
