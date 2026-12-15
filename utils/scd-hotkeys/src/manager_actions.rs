use std::collections::BTreeMap;

use crate::accelerator::{Accelerator, parse_accelerator};
use crate::action::HotkeyAction;
use crate::manager::{ActiveBinding, BindingOwner, Manager, State};
use crate::registrar::{HotkeyStatus, RegisterError};

impl Manager {
    pub(crate) fn reconcile_actions(&self, state: &mut State) {
        let mut targets: BTreeMap<HotkeyAction, Option<Accelerator>> = BTreeMap::new();
        for action in HotkeyAction::ALL {
            let active = state.enabled || state.forced.contains(&action);
            let parsed = if active {
                let raw = state.desired.get(action).trim();
                if raw.is_empty() {
                    None
                } else {
                    match parse_accelerator(raw) {
                        Ok(acc) => Some(acc),
                        Err(problem) => {
                            tracing::warn!(
                                action = action.as_str(),
                                %problem,
                                "skipping invalid hotkey"
                            );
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

        if !state.enabled && state.forced.is_empty() {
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
                tracing::info!(
                    action = action.as_str(),
                    accelerator = %acc,
                    id,
                    "registered hotkey"
                );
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

    pub(crate) fn unregister_all_actions(&self, state: &mut State) {
        let entries: Vec<(HotkeyAction, ActiveBinding)> =
            std::mem::take(&mut state.active).into_iter().collect();
        for (action, binding) in entries {
            self.unregister_action(state, action, binding);
        }
    }
}
