use std::future::Future;
use std::pin::Pin;
use std::time::Duration;

use serde_json::Value;
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;
use voice_chat::{CallResult, ChatBody, ChatEvent};

use super::round::{RoundEnd, play_round};
use super::stream::Refused;
use crate::history::VoiceToolMark;
use crate::tools::Ran;

pub const MAX_ROUNDS: usize = 8;
pub const MAX_ACTIONS: usize = 8;
pub const LAST_EVENT_WAIT: Duration = Duration::from_secs(5);

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

#[derive(Debug, Clone)]
pub struct ChatRequest {
    pub id: String,
    pub speak: bool,
    pub body: ChatBody,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TurnStatus {
    Ok,
    Cancelled,
    Failed(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TurnEnd {
    pub status: TurnStatus,
    pub say: String,
    pub kept: Option<String>,
    pub marks: Vec<VoiceToolMark>,
}

pub struct TurnHooks<FBody, FSend, FAct, FSay, FMark> {
    pub id: String,
    pub speak: bool,
    pub rounds: usize,
    pub token: CancellationToken,
    pub body: FBody,
    pub send: FSend,
    pub act: FAct,
    pub on_say: FSay,
    pub on_mark: FMark,
}

pub async fn run_turn<FBody, FSend, FutSend, FAct, FutAct, FSay, FMark>(
    mut hooks: TurnHooks<FBody, FSend, FAct, FSay, FMark>,
) -> TurnEnd
where
    FBody: FnMut(&[CallResult]) -> ChatBody,
    FSend: FnMut(ChatRequest, mpsc::UnboundedSender<ChatEvent>) -> FutSend,
    FutSend: Future<Output = Result<(), Refused>> + Send,
    FAct: FnMut(String, Value) -> FutAct,
    FutAct: Future<Output = Option<Ran>> + Send,
    FSay: FnMut(&str),
    FMark: FnMut(&VoiceToolMark),
{
    let mut marks: Vec<VoiceToolMark> = Vec::new();
    let mut results: Vec<CallResult> = Vec::new();
    let mut words = Transcript::default();

    for n in 1..=hooks.rounds.max(1) {
        let round = play_round(&mut hooks, &results, &mut words).await;
        for ran in &round.ran {
            marks.push(ran.mark.clone());
        }
        match round.end {
            RoundEnd::Cancelled => {
                return TurnEnd {
                    status: TurnStatus::Cancelled,
                    say: words.say,
                    kept: None,
                    marks,
                };
            }
            RoundEnd::Error(code) => {
                return TurnEnd {
                    status: TurnStatus::Failed(code),
                    say: words.say,
                    kept: None,
                    marks,
                };
            }
            RoundEnd::Done => {}
        }
        let returns_any = round.ran.iter().any(|ran| ran.returns);
        for ran in round.ran {
            results.push(CallResult {
                name: ran.name,
                args: ran.args,
                result: ran.result,
            });
        }
        results.extend(round.refused);
        if n >= hooks.rounds || !returns_any {
            return words.finish(marks);
        }
        words.gap = true;
    }

    words.finish(marks)
}

#[derive(Default)]
pub(super) struct Transcript {
    pub say: String,
    kept: String,
    pub gap: bool,
}

impl Transcript {
    pub fn hear(&mut self, text: &str, spoken: Option<&str>) -> String {
        let joint = if self.gap && !self.say.is_empty() && !self.say.ends_with(char::is_whitespace)
        {
            " "
        } else {
            ""
        };
        self.gap = false;
        let shown = format!("{joint}{text}");
        self.say.push_str(&shown);
        match spoken {
            Some(reading) => self.kept.push_str(&format!("{joint}[[{text}|{reading}]]")),
            None => self.kept.push_str(&shown),
        }
        shown
    }

    fn finish(self, marks: Vec<VoiceToolMark>) -> TurnEnd {
        let kept = (self.kept != self.say).then_some(self.kept);
        TurnEnd {
            status: TurnStatus::Ok,
            say: self.say,
            kept,
            marks,
        }
    }
}
