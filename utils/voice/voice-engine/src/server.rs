use crate::clip::Clip;
use crate::config::Language;

pub struct Ask<'a> {
    pub voice: &'a str,
    pub text: &'a str,
    pub kept: bool,
}

#[derive(Debug, PartialEq)]
pub struct Said {
    pub clip: Clip,
    pub revision: Option<String>,
}

pub trait Server: Send + Sync {
    fn say(&self, ask: &Ask, wanted: &dyn Fn() -> bool) -> Result<Said, String>;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListenAsk {
    pub language: Language,
    pub hints: Vec<String>,
    pub sample_rate: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ListenEvent {
    Ready,
    Partial(String),
    SpeechEnd,
    Final(String),
    Error(String),
}

pub trait ListenStream: Send {
    fn push(&mut self, samples: &[f32], end: bool) -> Result<(), String>;
    fn cancel(&mut self);
}

pub trait ListenServer: Send + Sync {
    fn open(
        &self,
        ask: ListenAsk,
        emit: Box<dyn Fn(ListenEvent) + Send + Sync>,
    ) -> Result<Box<dyn ListenStream>, String>;
}
