use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

use voice_audio::{CaptureError, ErrorCode, Event as CaptureEvent, Session};

use crate::Timing;
use crate::fell_quiet::Loudness;
use crate::machine::Msg;
use crate::server::ListenStream;

pub const CHUNK: usize = 1600;
pub(super) const REMOTE_CHUNK: usize = 4000;

pub struct Listen {
    pub r#gen: u64,
    pub session: Option<Session>,
    pub for_ask: bool,
    pub window: Option<Duration>,
    pub woken: bool,
    pub started: Instant,
    pub speech_seen: bool,
    pub quiet_since: Option<Instant>,
    pub finals: Vec<String>,
    pub buffer: Vec<f32>,
    pub said: Vec<f32>,
    pub loudness: Loudness,
    pub lost: Option<CaptureError>,
    pub remote: Option<Box<dyn ListenStream>>,
    pub remote_ending: Option<Instant>,
}

impl Listen {
    pub fn deadline(&self, timing: &Timing) -> Instant {
        if let Some(at) = self.remote_ending {
            return at;
        }
        let limit = if self.for_ask {
            self.started + timing.ask
        } else if let Some(window) = self.window.filter(|_| !self.speech_seen) {
            self.started + window
        } else if self.speech_seen {
            self.started + timing.max_utterance
        } else {
            self.started + timing.max_utterance.min(timing.no_speech)
        };
        match self.quiet_since {
            Some(quiet) => limit.min(quiet + self.pause(timing)),
            None => limit,
        }
    }

    pub fn pause(&self, timing: &Timing) -> Duration {
        let last = self.finals.last().map(String::as_str).unwrap_or_default();
        if voice_nlu::sounds_unfinished(last) {
            timing.unfinished_pause
        } else {
            timing.pause
        }
    }
}

pub fn capture_code(error: &CaptureError) -> &'static str {
    match error.code {
        ErrorCode::MicDenied => "mic_denied",
        ErrorCode::MicLost => "mic_lost",
        ErrorCode::MicBusy | ErrorCode::Other => "mic_busy",
    }
}

pub fn forward(events: Receiver<CaptureEvent>, inbox: Sender<Msg>, r#gen: u64, meter: bool) {
    let _ = std::thread::Builder::new()
        .name("voice-forward".into())
        .spawn(move || {
            for event in events {
                let msg = if meter {
                    Msg::Meter(r#gen, event)
                } else {
                    Msg::Capture(r#gen, event)
                };
                if inbox.send(msg).is_err() {
                    return;
                }
            }
            if !meter {
                let _ = inbox.send(Msg::Closed(r#gen));
            }
        });
}

pub fn take_events(session: &mut Session) -> Receiver<CaptureEvent> {
    std::mem::replace(&mut session.events, channel().1)
}
