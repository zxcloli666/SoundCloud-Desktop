use voice_engine::{CommandEvent, Outcome};

use super::turn::{TurnEnd, TurnStatus};
use crate::exec::execute::{StepKind, StepResult, intent_of};
use crate::texts::Reply;

#[derive(Debug, Clone)]
pub struct ChatStep {
    pub end: TurnEnd,
    pub undo: bool,
    pub ask: bool,
    pub talk: Option<bool>,
}

pub fn refusal(res: &StepResult) -> Option<String> {
    if let Some(code) = &res.refusal {
        return Some(code.clone());
    }
    let end = res.chat.as_ref()?;
    refusal_of(end)
}

pub fn refusal_of(end: &TurnEnd) -> Option<String> {
    let TurnStatus::Failed(code) = &end.status else {
        return None;
    };
    if code == "star_required" {
        return None;
    }
    if end.say.trim().is_empty() && end.marks.is_empty() {
        Some(code.clone())
    } else {
        None
    }
}

pub fn away_result(cmd: &CommandEvent, line: Reply) -> StepResult {
    let outcome = Outcome {
        ok: true,
        speech: line.speech,
        display: line.display.clone(),
        undo: false,
        ask: false,
        talk: None,
    };
    let chat = TurnEnd {
        status: TurnStatus::Ok,
        say: line.display,
        kept: None,
        marks: Vec::new(),
    };
    StepResult {
        kind: StepKind::Chat,
        outcome,
        intent: intent_of(cmd.intent),
        entity: None,
        refusal: None,
        chat: Some(chat),
    }
}

pub fn chat_result(cmd: &CommandEvent, step: ChatStep, ignored: StepResult) -> StepResult {
    let intent = intent_of(cmd.intent);
    match &step.end.status {
        TurnStatus::Cancelled => StepResult {
            kind: StepKind::Cancelled,
            outcome: Outcome {
                ok: false,
                speech: String::new(),
                display: String::new(),
                undo: step.undo,
                ask: false,
                talk: None,
            },
            intent,
            entity: None,
            refusal: None,
            chat: Some(step.end),
        },
        TurnStatus::Failed(_) => {
            let refusal = refusal_of(&step.end);
            StepResult {
                kind: StepKind::Failed,
                outcome: Outcome {
                    ok: false,
                    speech: String::new(),
                    display: String::new(),
                    undo: step.undo,
                    ask: false,
                    talk: None,
                },
                intent,
                entity: None,
                refusal,
                chat: Some(step.end),
            }
        }
        TurnStatus::Ok => {
            if step.end.say.trim().is_empty() && step.end.marks.is_empty() {
                return ignored;
            }
            StepResult {
                kind: StepKind::Chat,
                outcome: Outcome {
                    ok: true,
                    speech: String::new(),
                    display: step.end.say.clone(),
                    undo: step.undo,
                    ask: step.ask,
                    talk: step.talk,
                },
                intent,
                entity: None,
                refusal: None,
                chat: Some(step.end),
            }
        }
    }
}
