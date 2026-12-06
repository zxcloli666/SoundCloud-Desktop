use super::{ChatSession, REPLY_KEPT};
use crate::chat::turn::{TurnEnd, TurnStatus};
use crate::exec::execute::StepResult;
use crate::history::VoiceRowReply;
use crate::island::{VoiceChatPhase, VoiceIslandView};
use crate::live::VoiceErrorCode;
use voice_engine::CommandEvent;

impl ChatSession {
    pub fn open_hud(&self, cmd: &CommandEvent, initial: &str) {
        self.reply.open(&cmd.id, initial);
        self.island.set(VoiceIslandView::Chat {
            id: cmd.id.clone(),
            heard: cmd.heard.clone(),
            phase: VoiceChatPhase::Live,
            undo: None,
            voice_lost: false,
            chars: initial.chars().count() as u32,
        });
        let resting_until = self.resting_until();
        self.chat.change(|chat| {
            chat.busy = true;
            chat.phase = Some(VoiceChatPhase::Live);
            chat.resting_until = resting_until;
        });
    }

    pub fn close_hud(&self, id: &str, res: &StepResult, undo: Option<String>) {
        let Some(end) = &res.chat else {
            return;
        };
        let resting_until = self.resting_until();
        let next_phase = match &end.status {
            TurnStatus::Ok => Some(VoiceChatPhase::Done),
            TurnStatus::Cancelled => None,
            TurnStatus::Failed(_) => Some(VoiceChatPhase::Failed),
        };
        self.chat.change(|chat| {
            chat.busy = false;
            chat.phase = next_phase;
            chat.resting_until = resting_until;
        });
        match &end.status {
            TurnStatus::Ok => self.reply.finish(id, None),
            TurnStatus::Cancelled => self.reply.cancel(id),
            TurnStatus::Failed(code) => self.reply.finish(id, Some(code.clone())),
        }
        let VoiceIslandView::Chat {
            id: shown,
            heard,
            voice_lost,
            ..
        } = self.island.view()
        else {
            return;
        };
        if shown != id {
            return;
        }
        let chars = end.say.chars().count() as u32;
        let chat_view = |phase, undo| VoiceIslandView::Chat {
            id: shown.clone(),
            heard: heard.clone(),
            phase,
            undo,
            voice_lost,
            chars,
        };
        match &end.status {
            TurnStatus::Ok => self.island.set(chat_view(VoiceChatPhase::Done, undo)),
            TurnStatus::Cancelled => self.island.hide(),
            TurnStatus::Failed(code) if code == "star_required" => {
                self.island.set(VoiceIslandView::Error {
                    code: VoiceErrorCode::NotStar,
                });
            }
            TurnStatus::Failed(_) => self.island.set(chat_view(VoiceChatPhase::Failed, None)),
        }
    }

    pub fn row_reply(&self, end: &TurnEnd) -> VoiceRowReply {
        VoiceRowReply {
            voice: self.voice.config().speak.voice,
            text: end.say.chars().take(REPLY_KEPT).collect(),
            marks: end.marks.clone(),
            failed: match &end.status {
                TurnStatus::Failed(code) => Some(code.clone()),
                _ => None,
            },
        }
    }
}
