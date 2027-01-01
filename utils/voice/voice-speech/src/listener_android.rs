use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ExactKind {
    Letters,
    Pieces,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Model {
    Streaming,
    Batch,
}

pub struct Options {
    pub vad_model: PathBuf,
    pub asr_dir: PathBuf,
    pub model: Model,
    pub threads: i32,
    pub hotwords: Vec<String>,
    pub hotwords_score: f32,
    pub exact: Option<(PathBuf, ExactKind)>,
    pub exact_hotwords_score: f32,
    pub exact_threads: i32,
}

#[derive(Debug, PartialEq)]
pub enum Event {
    Partial(String),
    Final(String),
}

pub struct Listener;

impl Listener {
    pub fn open(_options: &Options) -> Result<Self, String> {
        Err("voice speech is unavailable on Android".into())
    }

    pub fn exact(&self, _samples: &[f32]) -> Option<String> {
        None
    }

    pub fn in_speech(&self) -> bool {
        false
    }

    pub fn push(&mut self, _samples: &[f32]) -> Vec<Event> {
        Vec::new()
    }

    pub fn finish(&mut self) -> Option<Event> {
        None
    }

    pub fn reset(&mut self) {}
}
