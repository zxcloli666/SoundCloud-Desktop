use std::fmt;
use std::time::Duration;

use crate::catalog::Candidates;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Looked {
    In(Duration),
    Cut(Duration),
    Remembered,
    Late,
    Unused,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ahead {
    pub chat: Option<Duration>,
    pub kept: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Timed {
    pub read: Duration,
    pub lookups: Vec<Looked>,
    pub total: Duration,
    pub ahead: Option<Ahead>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Spoke {
    pub lines: usize,
    pub chars: usize,
    pub first: Duration,
    pub voiced: Duration,
    pub waited: Duration,
    pub gaps: u32,
}

impl Looked {
    pub fn of(answer: &Result<Candidates, String>, took: Duration) -> Looked {
        match answer {
            Ok(answer) if answer.partial => Looked::Cut(took),
            _ => Looked::In(took),
        }
    }
}

impl fmt::Display for Looked {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Looked::In(took) => write!(f, "{} ms", took.as_millis()),
            Looked::Cut(took) => write!(f, "{} ms cut", took.as_millis()),
            Looked::Remembered => f.write_str("remembered"),
            Looked::Late => f.write_str("late"),
            Looked::Unused => f.write_str("unused"),
        }
    }
}

impl fmt::Display for Timed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let lookups: Vec<String> = self.lookups.iter().map(Looked::to_string).collect();
        write!(
            f,
            "phrase: parse {} ms, lookups {} [{}], total {} ms",
            self.read.as_millis(),
            lookups.len(),
            lookups.join(", "),
            self.total.as_millis()
        )?;
        match self.ahead {
            Some(ahead) => write!(f, ", {ahead}"),
            None => Ok(()),
        }
    }
}

impl fmt::Display for Spoke {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "speech: {} lines of {} chars, first sound after {} ms, {} ms of sound, waited {} ms in {} gaps",
            self.lines,
            self.chars,
            self.first.as_millis(),
            self.voiced.as_millis(),
            self.waited.as_millis(),
            self.gaps
        )
    }
}

impl fmt::Display for Ahead {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let end = if self.kept { "kept" } else { "dropped" };
        match self.chat {
            Some(ahead) => write!(f, "chat {} ms ahead, {end}", ahead.as_millis()),
            None => f.write_str("no chat ahead"),
        }
    }
}
