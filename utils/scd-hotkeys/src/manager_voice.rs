use std::sync::PoisonError;

use crate::accelerator::{ChordProblem, parse_accelerator};
use crate::manager::{BindingOwner, Manager, State, VoiceKeyEvent};
use crate::registrar::{HotkeyBackend, HotkeyStatus, RegisterError};

impl Manager {
    pub(crate) fn voice_status(&self) -> Option<HotkeyStatus> {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .voice_status
    }

    pub(crate) fn set_voice_key(
        &self,
        raw: Option<&str>,
    ) -> Result<Option<HotkeyStatus>, ChordProblem> {
        let desired = match raw.map(str::trim).filter(|text| !text.is_empty()) {
            Some(text) => Some(parse_accelerator(text)?),
            None => None,
        };
        let (status, emit_release) = {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            if state.voice_desired == desired {
                return Ok(state.voice_status);
            }
            let emit_release = self.unregister_voice(&mut state);
            state.voice_desired = desired;
            state.voice_status = None;
            if !state.suspended {
                self.register_desired_voice(&mut state);
            } else if desired.is_some() && self.backend != HotkeyBackend::Native {
                state.voice_status = Some(HotkeyStatus::Unsupported);
            }
            (state.voice_status, emit_release)
        };
        if emit_release {
            let _ = self.voice_tx.send(VoiceKeyEvent::Released);
        }
        Ok(status)
    }

    pub(crate) fn register_desired_voice(&self, state: &mut State) {
        let Some(acc) = state.voice_desired else {
            state.voice_status = None;
            return;
        };
        let id = acc.id();
        if state.owner_by_id.contains_key(&id) {
            tracing::warn!(accelerator = %acc, "voice key collides with active hotkey");
            state.voice_status = Some(HotkeyStatus::Taken);
            return;
        }
        match self.registrar.register(acc.to_hotkey()) {
            Ok(()) => {
                state.owner_by_id.insert(id, BindingOwner::Voice);
                state.voice_active = Some(acc);
                state.voice_status = Some(HotkeyStatus::Registered);
                tracing::debug!(accelerator = %acc, "registered voice key");
            }
            Err(RegisterError::Taken) => {
                tracing::warn!(accelerator = %acc, "voice key taken by OS");
                state.voice_status = Some(HotkeyStatus::Taken);
            }
            Err(RegisterError::Unsupported) => {
                state.voice_status = Some(HotkeyStatus::Unsupported);
            }
        }
    }

    pub(crate) fn unregister_voice(&self, state: &mut State) -> bool {
        let was_pressed = std::mem::replace(&mut state.voice_pressed, false);
        if let Some(old) = state.voice_active.take() {
            let id = old.id();
            if state.owner_by_id.get(&id) == Some(&BindingOwner::Voice) {
                state.owner_by_id.remove(&id);
            }
            if let Err(error) = self.registrar.unregister(old.to_hotkey()) {
                tracing::warn!(accelerator = %old, ?error, "failed to unregister voice key");
            }
        }
        was_pressed
    }
}
