use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::{Arc, Mutex, PoisonError};

use sc_app::Slice;
use serde::{Deserialize, Serialize};
use tokio::sync::broadcast;
use ts_rs::TS;

use crate::accelerator::Accelerator;
use crate::action::{GlobalHotkeys, HotkeyAction};
use crate::registrar::{HotkeyBackend, HotkeyStatus, KeyEvent, KeyState, Registrar};

pub type ActionCallback = Arc<dyn Fn(HotkeyAction) + Send + Sync>;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct HotkeysStatus {
    pub backend: HotkeyBackend,
    pub suspended: bool,
    #[serde(alias = "isDefault")]
    pub is_default: bool,
    pub statuses: BTreeMap<HotkeyAction, HotkeyStatus>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VoiceKeyEvent {
    Pressed,
    Released,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BindingOwner {
    Action(HotkeyAction),
    Voice,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ActiveBinding {
    pub(crate) accelerator: Accelerator,
    pub(crate) status: HotkeyStatus,
}

pub(crate) struct State {
    pub(crate) enabled: bool,
    pub(crate) suspended: bool,
    pub(crate) desired: GlobalHotkeys,
    pub(crate) forced: BTreeSet<HotkeyAction>,
    pub(crate) active: BTreeMap<HotkeyAction, ActiveBinding>,
    pub(crate) statuses: BTreeMap<HotkeyAction, HotkeyStatus>,
    pub(crate) owner_by_id: HashMap<u32, BindingOwner>,
    pub(crate) voice_desired: Option<Accelerator>,
    pub(crate) voice_active: Option<Accelerator>,
    pub(crate) voice_status: Option<HotkeyStatus>,
    pub(crate) voice_pressed: bool,
}

impl State {
    fn new() -> Self {
        Self {
            enabled: false,
            suspended: false,
            desired: GlobalHotkeys::default(),
            forced: BTreeSet::new(),
            active: BTreeMap::new(),
            statuses: BTreeMap::new(),
            owner_by_id: HashMap::new(),
            voice_desired: None,
            voice_active: None,
            voice_status: None,
            voice_pressed: false,
        }
    }
}

pub(crate) struct Manager {
    pub(crate) registrar: Box<dyn Registrar>,
    pub(crate) backend: HotkeyBackend,
    pub(crate) state: Mutex<State>,
    slice: Slice<HotkeysStatus>,
    on_action: ActionCallback,
    pub(crate) voice_tx: broadcast::Sender<VoiceKeyEvent>,
}

impl Manager {
    pub(crate) fn new(
        registrar: Box<dyn Registrar>,
        slice: Slice<HotkeysStatus>,
        on_action: ActionCallback,
        voice_tx: broadcast::Sender<VoiceKeyEvent>,
    ) -> Self {
        let backend = registrar.backend();
        Self {
            registrar,
            backend,
            state: Mutex::new(State::new()),
            slice,
            on_action,
            voice_tx,
        }
    }

    pub(crate) fn status(&self) -> HotkeysStatus {
        self.slice.get()
    }

    pub(crate) fn duplicate_owner(
        &self,
        canonical: &str,
        exclude: Option<HotkeyAction>,
    ) -> Option<HotkeyAction> {
        let state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        HotkeyAction::ALL
            .into_iter()
            .find(|&action| Some(action) != exclude && state.desired.get(action) == canonical)
    }

    pub(crate) fn apply(&self, enabled: bool, bindings: &GlobalHotkeys) {
        let next_slice = {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            state.enabled = enabled;
            state.desired = bindings.clone();
            if state.suspended {
                if !enabled && state.forced.is_empty() {
                    state.statuses.clear();
                }
            } else {
                self.reconcile_actions(&mut state);
            }
            self.snapshot(&state)
        };
        self.publish(next_slice);
    }

    pub(crate) fn set_forced_actions(&self, actions: &[HotkeyAction]) {
        let next_slice = {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            let next_forced: BTreeSet<HotkeyAction> = actions.iter().copied().collect();
            if state.forced == next_forced {
                return;
            }
            state.forced = next_forced;
            if !state.suspended {
                self.reconcile_actions(&mut state);
            }
            self.snapshot(&state)
        };
        self.publish(next_slice);
    }

    pub(crate) fn set_suspended(&self, suspended: bool) -> HotkeysStatus {
        let (next_slice, emit_release) = {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            if state.suspended == suspended {
                return self.snapshot(&state);
            }
            state.suspended = suspended;
            let emit_release = if suspended {
                self.unregister_all_actions(&mut state);
                self.unregister_voice(&mut state)
            } else {
                self.reconcile_actions(&mut state);
                self.register_desired_voice(&mut state);
                false
            };
            (self.snapshot(&state), emit_release)
        };
        if emit_release {
            let _ = self.voice_tx.send(VoiceKeyEvent::Released);
        }
        self.publish(next_slice.clone());
        next_slice
    }

    pub(crate) fn handle_event(&self, event: KeyEvent) {
        let dispatch = {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            if state.suspended {
                return;
            }
            match state.owner_by_id.get(&event.id).copied() {
                Some(BindingOwner::Action(action)) if event.state == KeyState::Pressed => {
                    Some(Dispatch::Action(action))
                }
                Some(BindingOwner::Voice) => {
                    let voice_event = match event.state {
                        KeyState::Pressed => {
                            state.voice_pressed = true;
                            VoiceKeyEvent::Pressed
                        }
                        KeyState::Released => {
                            state.voice_pressed = false;
                            VoiceKeyEvent::Released
                        }
                    };
                    Some(Dispatch::Voice(voice_event))
                }
                _ => None,
            }
        };
        match dispatch {
            Some(Dispatch::Action(action)) => {
                tracing::info!(
                    action = action.as_str(),
                    id = event.id,
                    "global hotkey triggered"
                );
                (self.on_action)(action);
            }
            Some(Dispatch::Voice(event)) => {
                let _ = self.voice_tx.send(event);
            }
            None => {}
        }
    }

    pub(crate) fn shutdown(&self) {
        let emit_release = {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            self.unregister_all_actions(&mut state);
            let release = self.unregister_voice(&mut state);
            state.statuses.clear();
            state.voice_status = None;
            release
        };
        if emit_release {
            let _ = self.voice_tx.send(VoiceKeyEvent::Released);
        }
    }

    fn snapshot(&self, state: &State) -> HotkeysStatus {
        HotkeysStatus {
            backend: self.backend,
            suspended: state.suspended,
            is_default: state.desired == GlobalHotkeys::default(),
            statuses: state.statuses.clone(),
        }
    }

    fn publish(&self, next: HotkeysStatus) {
        if self.slice.get() != next {
            self.slice.set(next);
        }
    }
}

enum Dispatch {
    Action(HotkeyAction),
    Voice(VoiceKeyEvent),
}
