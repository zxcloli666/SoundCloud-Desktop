use serde::{Deserialize, Serialize};

use crate::timing::{Spoke, Timed};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    Hotkey,
    Headset,
    Wake,
    Button,
    Hud,
    Typed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    Idle,
    Listening,
    Thinking,
    Asking,
    Speaking,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct StateEvent {
    pub state: State,
    pub source: Source,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input: Option<String>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub follow: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub talking: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct LevelEvent {
    pub input: String,
    pub rms: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PartialEvent {
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct WakeEvent {
    pub phrase: String,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct EntityEvent {
    pub kind: &'static str,
    pub name: String,
    pub artist: String,
    pub popularity: u64,
    pub id: String,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ScoredEvent {
    pub entity: EntityEvent,
    pub score: f32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub said: Option<SaidEvent>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct SaidEvent {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub artist: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "decision", rename_all = "snake_case")]
pub enum DecisionEvent {
    Act {
        pick: ScoredEvent,
    },
    Ask {
        first: ScoredEvent,
        second: Option<ScoredEvent>,
    },
    NotFound,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CommandEvent {
    pub id: String,
    pub source: Source,
    pub heard: String,
    pub normalized: String,
    pub intent: &'static str,
    pub kind_hint: Option<&'static str>,
    pub number: Option<u32>,
    pub decision: Option<DecisionEvent>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub chatless: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub candidates: Vec<EntityEvent>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub step: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub steps: Option<usize>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ErrorEvent {
    pub code: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct TurnEvent {
    pub id: String,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct HeardEvent {
    pub id: String,
    pub source: Source,
    pub heard: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    State(StateEvent),
    Level(LevelEvent),
    Partial(PartialEvent),
    Command(Box<CommandEvent>),
    Error(ErrorEvent),
    Cancelled(TurnEvent),
    Trouble(String),
    Timed(Timed),
    Spoke(Spoke),
    Heard(HeardEvent),
    Wake(WakeEvent),
    Previewing,
    Previewed,
}

impl Event {
    pub fn name(&self) -> &'static str {
        match self {
            Event::State(_) => "voice:state",
            Event::Level(_) => "voice:level",
            Event::Partial(_) => "voice:partial",
            Event::Command(_) => "voice:command",
            Event::Error(_) => "voice:error",
            Event::Cancelled(_) => "voice:cancelled",
            Event::Trouble(_) => "voice:trouble",
            Event::Timed(_) => "voice:timed",
            Event::Spoke(_) => "voice:spoke",
            Event::Heard(_) => "voice:heard",
            Event::Wake(_) => "voice:wake",
            Event::Previewing => "voice:previewing",
            Event::Previewed => "voice:previewed",
        }
    }

    pub fn error(code: &'static str, detail: Option<String>) -> Event {
        Event::Error(ErrorEvent { code, detail })
    }
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Outcome {
    pub ok: bool,
    pub speech: String,
    pub display: String,
    pub undo: bool,
    pub ask: bool,
    pub talk: Option<bool>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::timing::{Ahead, Looked};
    use std::time::Duration;

    #[test]
    fn the_timing_line_tells_the_parse_every_lookup_and_the_total() {
        let ms = Duration::from_millis;
        let timed = Timed {
            read: ms(2),
            lookups: vec![Looked::In(ms(640)), Looked::Late, Looked::Unused],
            total: ms(1502),
            ahead: None,
        };
        assert_eq!(
            timed.to_string(),
            "phrase: parse 2 ms, lookups 3 [640 ms, late, unused], total 1502 ms"
        );
        let plain = Timed {
            read: ms(0),
            lookups: Vec::new(),
            total: ms(0),
            ahead: None,
        };
        assert_eq!(
            plain.to_string(),
            "phrase: parse 0 ms, lookups 0 [], total 0 ms"
        );
    }

    #[test]
    fn the_speech_line_tells_the_first_sound_and_the_waits_between_lines() {
        let ms = Duration::from_millis;
        let spoke = Spoke {
            lines: 3,
            chars: 230,
            first: ms(840),
            voiced: ms(17250),
            waited: ms(1310),
            gaps: 2,
        };
        assert_eq!(
            spoke.to_string(),
            "speech: 3 lines of 230 chars, first sound after 840 ms, 17250 ms of sound, waited 1310 ms in 2 gaps"
        );
    }

    #[test]
    fn the_timing_line_tells_a_remembered_lookup_and_the_chat_started_ahead() {
        let ms = Duration::from_millis;
        let line = |lookups: Vec<Looked>, chat: Option<u64>, kept: bool| {
            let ahead = Some(Ahead {
                chat: chat.map(ms),
                kept,
            });
            let timed = Timed {
                read: ms(1),
                lookups,
                total: ms(1503),
                ahead,
            };
            timed.to_string()
        };
        assert_eq!(
            line(vec![Looked::Late], Some(1490), true),
            "phrase: parse 1 ms, lookups 1 [late], total 1503 ms, chat 1490 ms ahead, kept"
        );
        assert_eq!(
            line(vec![Looked::Remembered], Some(3), false),
            "phrase: parse 1 ms, lookups 1 [remembered], total 1503 ms, chat 3 ms ahead, dropped"
        );
        assert_eq!(
            line(vec![Looked::In(ms(700))], None, true),
            "phrase: parse 1 ms, lookups 1 [700 ms], total 1503 ms, no chat ahead"
        );
        assert_eq!(
            line(vec![Looked::Cut(ms(1800)), Looked::In(ms(90))], None, true),
            "phrase: parse 1 ms, lookups 2 [1800 ms cut, 90 ms], total 1503 ms, no chat ahead"
        );
    }
}
