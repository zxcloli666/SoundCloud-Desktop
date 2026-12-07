use std::sync::PoisonError;

use crate::action::{
    CloseDecision, ClosePreference, ClosePromptAction, CloseSaveFailedNotice, TrayAction,
    TrayShellEvent, decide_close,
};
use crate::manager::{Manager, TrayStatus};

impl Manager {
    pub(crate) fn close_decision(&self) -> CloseDecision {
        let state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        decide_close(state.close_preference, state.available)
    }

    pub(crate) fn set_close_preference(&self, preference: ClosePreference) -> TrayStatus {
        let next = {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            state.close_preference = preference;
            if preference != ClosePreference::Ask {
                state.close_prompt_open = false;
            }
            self.snapshot(&state)
        };
        self.publish(next.clone());
        next
    }

    pub(crate) fn request_close(&self) -> CloseDecision {
        let (decision, opened) = {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            let decision = decide_close(state.close_preference, state.available);
            if decision == CloseDecision::Ask {
                if state.close_prompt_open {
                    return decision;
                }
                state.close_prompt_open = true;
                let next = self.snapshot(&state);
                drop(state);
                self.publish(next);
                (decision, true)
            } else {
                (decision, false)
            }
        };
        if opened {
            self.close_prompt_event.emit(&());
            let _ = self.shell_tx.send(TrayShellEvent::AskClose);
        }
        decision
    }

    pub(crate) fn dismiss_close_prompt(&self) {
        let next = {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            if !state.close_prompt_open {
                return;
            }
            state.close_prompt_open = false;
            self.snapshot(&state)
        };
        self.publish(next);
    }

    pub(crate) async fn choose_close_prompt(&self, action: ClosePromptAction, remember: bool) {
        let saved = if remember {
            match &self.on_close_save {
                Some(callback) => match callback(action).await {
                    Ok(()) => true,
                    Err(reason) => {
                        self.close_save_failed_event
                            .emit(&CloseSaveFailedNotice { reason });
                        false
                    }
                },
                None => true,
            }
        } else {
            false
        };
        let next = {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            if saved {
                state.close_preference = action.preference();
            }
            state.close_prompt_open = false;
            self.snapshot(&state)
        };
        self.publish(next);
        match action {
            ClosePromptAction::Tray => self.hide_window(),
            ClosePromptAction::Quit => self.quit(),
        }
    }

    pub(crate) fn show_window(&self) {
        let _ = self.shell_tx.send(TrayShellEvent::ShowWindow);
    }

    pub(crate) fn hide_window(&self) {
        self.dismiss_close_prompt();
        let _ = self.shell_tx.send(TrayShellEvent::HideWindow);
    }

    pub(crate) fn quit(&self) {
        self.dismiss_close_prompt();
        self.hide_menu_panel();
        self.popover.persist();
        let _ = self.shell_tx.send(TrayShellEvent::Quit);
        (self.on_action)(TrayAction::Quit);
    }
}
