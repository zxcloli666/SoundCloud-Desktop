use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex, PoisonError};

use sc_app::Slice;
use serde::{Deserialize, Serialize};
use tokio::sync::broadcast;
use ts_rs::TS;

use crate::accelerator::{Accelerator, ChordProblem, parse_accelerator};
use crate::action::{GlobalHotkeys, HotkeyAction};
use crate::registrar::{HotkeyBackend, HotkeyStatus, KeyEvent, KeyState, RegisterError, Registrar};

pub type ActionCallback = Arc<dyn Fn(HotkeyAction) + Send + Sync>;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct HotkeysStatus {
    pub backend: HotkeyBackend,
    pub suspended: bool,
    pub statuses: BTreeMap<HotkeyAction, HotkeyStatus>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VoiceKeyEvent {
    Pressed,
    Released,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BindingOwner {
    Action(HotkeyAction),
    Voice,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ActiveBinding {
    accelerator: Accelerator,
    status: HotkeyStatus,
}

struct State {
    enabled: bool,
    suspended: bool,
    desired: GlobalHotkeys,
    active: BTreeMap<HotkeyAction, ActiveBinding>,
    statuses: BTreeMap<HotkeyAction, HotkeyStatus>,
    owner_by_id: HashMap<u32, BindingOwner>,
    voice_desired: Option<Accelerator>,
    voice_active: Option<Accelerator>,
    voice_status: Option<HotkeyStatus>,
    voice_pressed: bool,
}

impl State {
    fn new() -> Self {
        Self {
            enabled: false,
            suspended: false,
            desired: GlobalHotkeys::default(),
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
    registrar: Box<dyn Registrar>,
    backend: HotkeyBackend,
    state: Mutex<State>,
    slice: Slice<HotkeysStatus>,
    on_action: ActionCallback,
    voice_tx: broadcast::Sender<VoiceKeyEvent>,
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

    pub(crate) fn voice_status(&self) -> Option<HotkeyStatus> {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .voice_status
    }

    pub(crate) fn apply(&self, enabled: bool, bindings: &GlobalHotkeys) {
        let next_slice = {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            state.enabled = enabled;
            state.desired = bindings.clone();
            if state.suspended {
                if !enabled {
                    state.statuses.clear();
                }
            } else {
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
            Some(Dispatch::Action(action)) => (self.on_action)(action),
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

    fn reconcile_actions(&self, state: &mut State) {
        let mut targets: BTreeMap<HotkeyAction, Option<Accelerator>> = BTreeMap::new();
        for action in HotkeyAction::ALL {
            let parsed = if state.enabled {
                let raw = state.desired.get(action).trim();
                if raw.is_empty() {
                    None
                } else {
                    match parse_accelerator(raw) {
                        Ok(acc) => Some(acc),
                        Err(problem) => {
                            tracing::warn!(action = action.as_str(), %problem, "skipping invalid hotkey");
                            None
                        }
                    }
                }
            } else {
                None
            };
            targets.insert(action, parsed);
        }

        for action in HotkeyAction::ALL {
            let target = targets[&action];
            let unchanged = state
                .active
                .get(&action)
                .is_some_and(|prev| target == Some(prev.accelerator));
            if unchanged {
                continue;
            }
            if let Some(prev) = state.active.remove(&action) {
                self.unregister_action(state, action, prev);
            }
            state.statuses.remove(&action);
        }

        if !state.enabled {
            state.statuses.clear();
            return;
        }

        for action in HotkeyAction::ALL {
            let Some(acc) = targets[&action] else {
                continue;
            };
            if state.active.contains_key(&action) {
                continue;
            }
            let status = self.register_action(state, action, acc);
            state.active.insert(
                action,
                ActiveBinding {
                    accelerator: acc,
                    status,
                },
            );
            state.statuses.insert(action, status);
        }
    }

    fn register_action(
        &self,
        state: &mut State,
        action: HotkeyAction,
        acc: Accelerator,
    ) -> HotkeyStatus {
        let id = acc.id();
        if state.owner_by_id.contains_key(&id) {
            tracing::warn!(
                action = action.as_str(),
                accelerator = %acc,
                "hotkey collides with another active binding"
            );
            return HotkeyStatus::Taken;
        }
        match self.registrar.register(acc.to_hotkey()) {
            Ok(()) => {
                state.owner_by_id.insert(id, BindingOwner::Action(action));
                tracing::debug!(action = action.as_str(), accelerator = %acc, "registered hotkey");
                HotkeyStatus::Registered
            }
            Err(RegisterError::Taken) => {
                tracing::warn!(action = action.as_str(), accelerator = %acc, "hotkey taken by OS");
                HotkeyStatus::Taken
            }
            Err(RegisterError::Unsupported) => HotkeyStatus::Unsupported,
        }
    }

    fn unregister_action(&self, state: &mut State, action: HotkeyAction, prev: ActiveBinding) {
        if prev.status != HotkeyStatus::Registered {
            return;
        }
        let id = prev.accelerator.id();
        if state.owner_by_id.get(&id) == Some(&BindingOwner::Action(action)) {
            state.owner_by_id.remove(&id);
        }
        if let Err(error) = self.registrar.unregister(prev.accelerator.to_hotkey()) {
            tracing::warn!(
                action = action.as_str(),
                accelerator = %prev.accelerator,
                ?error,
                "failed to unregister hotkey"
            );
        }
    }

    fn unregister_all_actions(&self, state: &mut State) {
        let entries: Vec<(HotkeyAction, ActiveBinding)> =
            std::mem::take(&mut state.active).into_iter().collect();
        for (action, binding) in entries {
            self.unregister_action(state, action, binding);
        }
    }

    fn register_desired_voice(&self, state: &mut State) {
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

    fn unregister_voice(&self, state: &mut State) -> bool {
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

    fn snapshot(&self, state: &State) -> HotkeysStatus {
        HotkeysStatus {
            backend: self.backend,
            suspended: state.suspended,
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
