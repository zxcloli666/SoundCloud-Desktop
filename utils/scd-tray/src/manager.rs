use std::sync::{Arc, Mutex, PoisonError};

use sc_app::{Event, Slice};
use serde::{Deserialize, Serialize};
use tokio::sync::broadcast;
use ts_rs::TS;

use crate::action::{
    CloseDecision, ClosePreference, LeftClickAction, TrayAction, TrayAnchor, TrayShellEvent,
    decide_close,
};
use crate::driver::{TrayBackend, TrayDriver};
use crate::icon::TrayIconImage;
use crate::menu::{MenuState, diff_menu, truncate_tooltip};
use crate::menu_panel::MenuPanelHandle;
use crate::popover::PopoverState;
use crate::rpc::OpenRouteArgs;
use crate::taskbar::{TaskbarHandle, TaskbarState};

pub type ActionCallback = Arc<dyn Fn(TrayAction) + Send + Sync>;
pub type AvailabilityCallback = Arc<dyn Fn(bool) + Send + Sync>;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(optional_fields = nullable)]
pub struct TrayStatus {
    pub available: bool,
    pub backend: TrayBackend,
    pub reason: Option<String>,
    pub close_decision: CloseDecision,
    pub popover_open: bool,
}

pub(crate) struct State {
    pub(crate) menu: MenuState,
    pub(crate) close_preference: ClosePreference,
    pub(crate) left_click: LeftClickAction,
    pub(crate) base_icon: TrayIconImage,
    pub(crate) unread: bool,
    pub(crate) available: bool,
    pub(crate) reason: Option<String>,
    pub(crate) popover_open: bool,
    pub(crate) menu_dark: bool,
}

pub(crate) struct Manager {
    pub(crate) driver: Box<dyn TrayDriver>,
    backend: TrayBackend,
    pub(crate) state: Mutex<State>,
    slice: Slice<TrayStatus>,
    pub(crate) popover_event: Event<TrayAnchor>,
    close_prompt_event: Event<()>,
    pub(crate) navigate_event: Event<OpenRouteArgs>,
    pub(crate) shell_tx: broadcast::Sender<TrayShellEvent>,
    pub(crate) on_action: ActionCallback,
    on_availability: Option<AvailabilityCallback>,
    taskbar: Mutex<Option<TaskbarHandle>>,
    pub(crate) menu_panel: Mutex<Option<MenuPanelHandle>>,
    pub(crate) popover: PopoverState,
}

impl Manager {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new(
        driver: Box<dyn TrayDriver>,
        initial_menu: MenuState,
        close_preference: ClosePreference,
        left_click: LeftClickAction,
        base_icon: TrayIconImage,
        slice: Slice<TrayStatus>,
        popover_event: Event<TrayAnchor>,
        close_prompt_event: Event<()>,
        navigate_event: Event<OpenRouteArgs>,
        shell_tx: broadcast::Sender<TrayShellEvent>,
        on_action: ActionCallback,
        on_availability: Option<AvailabilityCallback>,
        popover: PopoverState,
    ) -> Self {
        let backend = driver.backend();
        let available = driver.available();
        let reason = driver.reason();
        Self {
            driver,
            backend,
            state: Mutex::new(State {
                menu: initial_menu,
                close_preference,
                left_click,
                base_icon,
                unread: false,
                available,
                reason,
                popover_open: false,
                menu_dark: true,
            }),
            slice,
            popover_event,
            close_prompt_event,
            navigate_event,
            shell_tx,
            on_action,
            on_availability,
            taskbar: Mutex::new(None),
            menu_panel: Mutex::new(None),
            popover,
        }
    }

    pub(crate) fn status(&self) -> TrayStatus {
        self.slice.get()
    }

    pub(crate) fn close_decision(&self) -> CloseDecision {
        let state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        decide_close(state.close_preference, state.available)
    }

    pub(crate) fn request_close(&self) -> CloseDecision {
        let decision = self.close_decision();
        if decision == CloseDecision::Ask {
            self.close_prompt_event.emit(&());
            let _ = self.shell_tx.send(TrayShellEvent::AskClose);
        }
        decision
    }

    pub(crate) fn sync_menu(&self, next: MenuState) {
        let (changes, taskbar_state) = {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            let changes = diff_menu(&state.menu, &next);
            if changes.is_empty() {
                return;
            }
            let taskbar_state = TaskbarState::from(&next);
            state.menu = next.clone();
            (changes, taskbar_state)
        };
        self.driver.apply_menu(&changes);
        self.driver.sync_menu_state(&next);
        if let Some(taskbar) = self
            .taskbar
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
        {
            taskbar.sync(taskbar_state);
        }
    }

    pub(crate) fn taskbar_state(&self) -> TaskbarState {
        let state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        TaskbarState::from(&state.menu)
    }

    pub(crate) fn set_close_preference(&self, preference: ClosePreference) -> TrayStatus {
        let next = {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            state.close_preference = preference;
            self.snapshot(&state)
        };
        self.publish(next.clone());
        next
    }

    pub(crate) fn set_left_click(&self, action: LeftClickAction) {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .left_click = action;
    }

    pub(crate) fn set_popover_open(&self, open: bool) {
        let next = {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            if state.popover_open == open {
                return;
            }
            state.popover_open = open;
            self.snapshot(&state)
        };
        self.publish(next);
    }

    pub(crate) fn flip_popover_open(&self) -> bool {
        let (open, next) = {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            state.popover_open = !state.popover_open;
            (state.popover_open, self.snapshot(&state))
        };
        self.publish(next);
        open
    }

    pub(crate) fn set_unread(&self, unread: bool) {
        let image = {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            if state.unread == unread {
                return;
            }
            state.unread = unread;
            if unread {
                state.base_icon.with_unread_dot()
            } else {
                state.base_icon.clone()
            }
        };
        self.driver.set_icon(&image);
    }

    pub(crate) fn set_icon(&self, icon: TrayIconImage) {
        let image = {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            state.base_icon = icon;
            if state.unread {
                state.base_icon.with_unread_dot()
            } else {
                state.base_icon.clone()
            }
        };
        self.driver.set_icon(&image);
    }

    pub(crate) fn set_tooltip(&self, tooltip: &str) {
        let safe = truncate_tooltip(tooltip);
        self.driver.set_tooltip(&safe);
    }

    pub(crate) fn set_bar_title(&self, title: Option<&str>) {
        self.driver.set_bar_title(title);
    }

    pub(crate) fn set_availability(&self, available: bool, reason: Option<String>) {
        let (changed, next) = {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            let changed = state.available != available;
            state.available = available;
            state.reason = if available { None } else { reason };
            (changed, self.snapshot(&state))
        };
        self.publish(next);
        if changed && let Some(callback) = &self.on_availability {
            callback(available);
        }
    }

    pub(crate) fn attach_taskbar(&self, taskbar: Option<TaskbarHandle>) {
        let mut slot = self.taskbar.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(previous) = slot.take() {
            previous.shutdown();
        }
        *slot = taskbar;
    }

    pub(crate) fn action_callback(&self) -> ActionCallback {
        Arc::clone(&self.on_action)
    }

    pub(crate) fn shutdown(&self) {
        self.popover.persist();
        if let Some(panel) = self
            .menu_panel
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
        {
            panel.shutdown();
        }
        if let Some(taskbar) = self
            .taskbar
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
        {
            taskbar.shutdown();
        }
        self.driver.shutdown();
    }

    fn snapshot(&self, state: &State) -> TrayStatus {
        TrayStatus {
            available: state.available,
            backend: self.backend,
            reason: state.reason.clone(),
            close_decision: decide_close(state.close_preference, state.available),
            popover_open: state.popover_open,
        }
    }

    fn publish(&self, next: TrayStatus) {
        if self.slice.get() != next {
            self.slice.set(next);
        }
    }
}
