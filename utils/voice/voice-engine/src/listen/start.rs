use std::time::{Duration, Instant};

use voice_audio::Purpose;

use crate::config::Mode as EngineMode;
use crate::event::State;
use crate::fell_quiet::Loudness;
use crate::machine::{Core, Msg, Phase};
use crate::server::ListenAsk;

use super::capture::{CHUNK, Listen, REMOTE_CHUNK, capture_code, forward, take_events};

impl Core {
    pub fn listen(&mut self, for_ask: bool) {
        self.listen_with(for_ask, None);
    }

    pub(super) fn listen_with(&mut self, for_ask: bool, window: Option<Duration>) {
        if self.config.mode == EngineMode::Server {
            return self.listen_remote(for_ask, window);
        }
        if !self.star {
            return self.refuse_with(for_ask, window, "not_star", None);
        }
        if self.listener_models().is_none() {
            return self.refuse_with(for_ask, window, "no_models", None);
        }
        self.unwatch();
        let request = self.request(Purpose::Utterance);
        let mut session = match self.deps.capture.start(&request, &self.deps.devices) {
            Ok(session) => session,
            Err(error) => {
                return self.refuse_with(for_ask, window, capture_code(&error), Some(error.detail));
            }
        };
        if let Err(code) = self.ensure_listener() {
            return self.refuse_with(for_ask, window, code, None);
        }
        let r#gen = self.next_gen();
        forward(take_events(&mut session), self.inbox.clone(), r#gen, false);
        let input = session.inputs.first().map(|d| d.id.clone());
        self.last_input = input.clone();
        if session.echo_cancel.iter().any(|on| *on) {
            self.deps.output.reference(true);
        }
        self.deps.output.duck(self.config.duck);
        if let Some(listener) = self.listener.as_mut() {
            listener.2.reset();
        }
        self.warm_voice();
        self.release_at = None;
        self.phase = Phase::Listening(Box::new(Listen {
            r#gen,
            session: Some(session),
            for_ask,
            window,
            woken: false,
            started: Instant::now(),
            speech_seen: false,
            quiet_since: None,
            finals: Vec::new(),
            buffer: Vec::with_capacity(CHUNK * 2),
            said: Vec::new(),
            loudness: Loudness::default(),
            lost: None,
            remote: None,
            remote_ending: None,
        }));
        let state = if for_ask {
            State::Asking
        } else {
            State::Listening
        };
        self.emit_state(state, input);
    }

    fn listen_remote(&mut self, for_ask: bool, window: Option<Duration>) {
        if !self.star {
            return self.refuse_with(for_ask, window, "not_star", None);
        }
        let Some(stt) = self.deps.stt.clone() else {
            return self.refuse_with(for_ask, window, "server_stt_unavailable", None);
        };
        self.unwatch();
        let request = self.request(Purpose::Utterance);
        let mut session = match self.deps.capture.start(&request, &self.deps.devices) {
            Ok(session) => session,
            Err(error) => {
                return self.refuse_with(for_ask, window, capture_code(&error), Some(error.detail));
            }
        };
        let r#gen = self.next_gen();
        let hints = self
            .config
            .boosts
            .spoken
            .iter()
            .chain(&self.config.boosts.artists)
            .cloned()
            .collect();
        let ask = ListenAsk {
            language: self.config.language,
            hints,
            sample_rate: voice_speech::SAMPLE_RATE as u32,
        };
        let inbox = self.inbox.clone();
        let stream = match stt.open(
            ask,
            Box::new(move |event| {
                let _ = inbox.send(Msg::RemoteListen(r#gen, event));
            }),
        ) {
            Ok(stream) => stream,
            Err(detail) => {
                return self.refuse_with(for_ask, window, "server_stt_unavailable", Some(detail));
            }
        };
        forward(take_events(&mut session), self.inbox.clone(), r#gen, false);
        let input = session.inputs.first().map(|d| d.id.clone());
        self.last_input = input.clone();
        if session.echo_cancel.iter().any(|on| *on) {
            self.deps.output.reference(true);
        }
        self.deps.output.duck(self.config.duck);
        self.warm_voice();
        self.release_at = None;
        self.phase = Phase::Listening(Box::new(Listen {
            r#gen,
            session: Some(session),
            for_ask,
            window,
            woken: false,
            started: Instant::now(),
            speech_seen: false,
            quiet_since: None,
            finals: Vec::new(),
            buffer: Vec::with_capacity(REMOTE_CHUNK * 2),
            said: Vec::new(),
            loudness: Loudness::default(),
            lost: None,
            remote: Some(stream),
            remote_ending: None,
        }));
        let state = if for_ask {
            State::Asking
        } else {
            State::Listening
        };
        self.emit_state(state, input);
    }

    fn refuse_with(
        &mut self,
        for_ask: bool,
        window: Option<Duration>,
        code: &'static str,
        detail: Option<String>,
    ) {
        match window {
            Some(_) => {
                self.talking = false;
                self.go_idle();
            }
            None => self.refuse(code, detail, for_ask),
        }
    }

    fn refuse(&mut self, code: &'static str, detail: Option<String>, for_ask: bool) {
        self.fail(code, detail);
        if !for_ask {
            self.go_idle();
        }
    }
}
