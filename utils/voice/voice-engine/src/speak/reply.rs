use std::collections::VecDeque;
use std::time::{Duration, Instant};

use crate::Timing;
use crate::config::{Config, Language};
use crate::draft::Draft;
use crate::pauses::{Mark, Pauses};
use crate::plain;
use crate::speech::Speech;
use crate::timing::Spoke;
use crate::tts::{Say, Source};

pub struct Reply {
    source: Source,
    language: Language,
    speed: f32,
    pitch: f32,
    pub(super) lines: VecDeque<Line>,
    pauses: Option<Pauses>,
    pub(super) speech: Option<Speech>,
    pub(super) broken: bool,
    pub(super) until: Option<Instant>,
    pub(super) turn: Option<String>,
    pub(super) asked: Instant,
    pub(super) first: Option<Duration>,
    said: (usize, usize),
}

pub(super) struct Line {
    pub(super) r#gen: u64,
    draft: Option<Draft>,
    mark: Mark,
}

impl Reply {
    pub(super) fn new(source: Source, config: &Config) -> Reply {
        Reply {
            source,
            language: config.language,
            speed: config.speak.speed,
            pitch: config.speak.pitch,
            lines: VecDeque::new(),
            pauses: None,
            speech: None,
            broken: false,
            until: None,
            turn: None,
            asked: Instant::now(),
            first: None,
            said: (0, 0),
        }
    }

    pub(super) fn patience(&self, timing: &Timing) -> Duration {
        match self.source {
            Source::Server { .. } => timing.server,
            _ => timing.synth,
        }
    }

    pub(super) fn line(
        &mut self,
        r#gen: u64,
        text: String,
        until: Instant,
        turn: Option<&str>,
    ) -> Say {
        if self.lines.is_empty() {
            self.until = Some(until);
        }
        if let Some(turn) = turn {
            self.turn = Some(turn.to_string());
        }
        let mark = Mark::of(&text);
        self.said.0 += 1;
        self.said.1 += text.chars().count();
        let text = match self.source {
            Source::Qwen { .. } | Source::Server { .. } => plain::text(&text, self.language),
            _ => text,
        };
        self.lines.push_back(Line {
            r#gen,
            draft: Some(Draft::new(&text)),
            mark,
        });
        Say {
            r#gen,
            text,
            language: self.language,
            source: self.source.clone(),
            speed: self.speed,
            pitch: self.pitch,
            kept: turn.is_none(),
        }
    }

    pub(super) fn take(&mut self, rate: u32, samples: Vec<f32>, now: Instant) -> bool {
        let Some(line) = self.lines.front_mut() else {
            return false;
        };
        let queued = self.speech.as_ref().map_or(0.0, |speech| speech.lead(now));
        let drafted = line.draft.as_ref().map_or(0.0, Draft::seconds);
        let pauses = self.pauses.get_or_insert_with(|| Pauses::new(rate));
        let samples = pauses.push(samples, queued + drafted);
        if samples.is_empty() {
            return false;
        }
        let Some(draft) = line.draft.as_mut() else {
            if let Some(speech) = self.speech.as_mut() {
                speech.take(samples, now);
            }
            return false;
        };
        draft.take(rate, samples, now);
        let lead = self.speech.as_ref().map_or(0.0, |speech| speech.lead(now));
        draft.ready(now, lead)
    }

    pub(super) fn draft(&mut self) -> Option<Draft> {
        let draft = self.lines.front_mut()?.draft.take()?;
        Some(draft).filter(|draft| !draft.samples.is_empty())
    }

    pub(super) fn ended(&mut self) {
        let line = self.lines.pop_front();
        if let (Some(line), Some(pauses)) = (line, self.pauses.as_mut()) {
            pauses.line_ended(line.mark);
        }
    }

    pub(super) fn last_sound(&mut self) -> Vec<f32> {
        self.pauses.as_mut().map(Pauses::finish).unwrap_or_default()
    }

    pub(super) fn spoke(&self) -> Option<Spoke> {
        let speech = self.speech.as_ref()?;
        let (waited, gaps) = speech.waited();
        Some(Spoke {
            lines: self.said.0,
            chars: self.said.1,
            first: self.first?,
            voiced: speech.voiced(),
            waited,
            gaps,
        })
    }

    pub(super) fn busy(&self, now: Instant) -> bool {
        !self.lines.is_empty() || self.speech.as_ref().is_some_and(|s| s.dry() > now)
    }

    pub(super) fn deadline(&self) -> Option<Instant> {
        let tick = self.speech.as_ref().and_then(Speech::tick);
        [self.until, tick].into_iter().flatten().min()
    }
}
