use std::sync::PoisonError;
use std::sync::atomic::Ordering;

use voice_chat::{CallResult, ChatBody};
use voice_engine::EntityEvent;

use super::ChatSession;
use crate::chat::dialog::{Exchange, dialog_messages, with_exchange};
use crate::chat::turn::TurnEnd;
use crate::chat::wire::{WireInput, make_body};
use crate::readings::marked;

impl ChatSession {
    pub(super) fn record_ok(&self, text: &str, end: &TurnEnd) {
        self.unanswered
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clear();
        if let Some(kept) = &end.kept {
            let pairs = marked(kept);
            if !pairs.is_empty() {
                self.voice.learn_readings(&pairs);
            }
        }
        let assistant = end.kept.clone().unwrap_or_else(|| end.say.clone());
        let exchange = Exchange {
            at: self.voice.now(),
            user: text.to_owned(),
            assistant,
        };
        let mut dialog = self.dialog.lock().unwrap_or_else(PoisonError::into_inner);
        *dialog = with_exchange(&dialog, exchange);
    }

    pub(super) fn joined_text(&self, id: &str, heard: &str, now: i64) -> String {
        let pending = self
            .active
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
            .map(|active| active.turn.clone());
        self.unanswered
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .text(id, heard, now, pending.as_ref())
    }

    pub(super) fn build_body(
        &self,
        text: &str,
        candidates: &[EntityEvent],
        results: &[CallResult],
        now: i64,
        quiet: bool,
    ) -> ChatBody {
        let history = dialog_messages(
            &self.dialog.lock().unwrap_or_else(PoisonError::into_inner),
            now,
        );
        make_body(WireInput {
            text,
            config: self.voice.config(),
            view: self.port.view(),
            notes: self.voice.notes(),
            tools: self.tools.specs(),
            history,
            candidates,
            results,
            now,
            quiet,
            talking: self.talking.load(Ordering::Relaxed),
        })
    }
}
