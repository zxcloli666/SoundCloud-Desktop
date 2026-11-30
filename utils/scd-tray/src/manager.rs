use std::sync::{Arc, Mutex, PoisonError};

use sc_app::{Event, Slice};
use serde::{Deserialize, Serialize};
use tokio::sync::broadcast;
use ts_rs::TS;

use crate::action::{
    CloseDecision, ClosePreference, LeftClickAction, TrayAction, TrayAnchor, TrayShellEvent,
    decide_close,
};
use crate::driver::{RawTrayEvent, TrayBackend, TrayDriver};
use crate::icon::TrayIconImage;
use crate::menu::{MenuState, diff_menu};
use crate::taskbar::TaskbarHandle;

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
}

struct State {
    menu: MenuState,
    close_preference: ClosePreference,
    left_click: LeftClickAction,
    base_icon: TrayIconImage,
    unread: bool,
    available: bool,
    reason: Option<String>,
}

pub(crate) struct Manager {
    driver: Box<dyn TrayDriver>,
    backend: TrayBackend,
    state: Mutex<State>,
    slice: Slice<TrayStatus>,
    popover_event: Event<TrayAnchor>,
    close_prompt_event: Event<()>,
    shell_tx: broadcast::Sender<TrayShellEvent>,
    on_action: ActionCallback,
    on_availability: Option<AvailabilityCallback>,
    taskbar: Mutex<Option<TaskbarHandle>>,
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
        shell_tx: broadcast::Sender<TrayShellEvent>,
        on_action: ActionCallback,
        on_availability: Option<AvailabilityCallback>,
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
            }),
            slice,
            popover_event,
            close_prompt_event,
            shell_tx,
            on_action,
            on_availability,
            taskbar: Mutex::new(None),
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
        let changes = {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            let changes = diff_menu(&state.menu, &next);
            if changes.is_empty() {
                return;
            }
            state.menu = next;
            changes
        };
        self.driver.apply_menu(&changes);
        if let Some(taskbar) = self
            .taskbar
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
        {
            taskbar.sync(next);
        }
    }

    pub(crate) fn menu_state(&self) -> MenuState {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .menu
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
        self.driver.set_tooltip(tooltip);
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

    pub(crate) fn show_window(&self) {
        let _ = self.shell_tx.send(TrayShellEvent::ShowWindow);
    }

    pub(crate) fn hide_popover(&self) {
        let _ = self.shell_tx.send(TrayShellEvent::HidePopover);
    }

    pub(crate) fn handle_raw(&self, event: RawTrayEvent) {
        match event {
            RawTrayEvent::Menu(item) => self.trigger_action(item.action(), None),
            RawTrayEvent::LeftClick { cursor, rect } => {
                let action = self
                    .state
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .left_click;
                match action {
                    LeftClickAction::ShowWindow => {
                        self.trigger_action(TrayAction::ShowWindow, None)
                    }
                    LeftClickAction::MiniPlayer => {
                        let anchor = TrayAnchor {
                            cursor_x: cursor.map(|point| point.0),
                            cursor_y: cursor.map(|point| point.1),
                            rect: rect.or_else(|| self.driver.icon_rect()),
                        };
                        self.trigger_action(TrayAction::ToggleMiniPlayer, Some(anchor));
                    }
                }
            }
            RawTrayEvent::AvailabilityChanged { available, reason } => {
                self.set_availability(available, reason);
            }
        }
    }

    pub(crate) fn trigger_action(&self, action: TrayAction, anchor: Option<TrayAnchor>) {
        match action {
            TrayAction::ShowWindow => {
                let _ = self.shell_tx.send(TrayShellEvent::ShowWindow);
            }
            TrayAction::ToggleMiniPlayer => {
                let anchor = anchor.unwrap_or_else(|| TrayAnchor {
                    cursor_x: None,
                    cursor_y: None,
                    rect: self.driver.icon_rect(),
                });
                self.popover_event.emit(&anchor);
                let _ = self.shell_tx.send(TrayShellEvent::TogglePopover { anchor });
            }
            TrayAction::Quit => {
                let _ = self.shell_tx.send(TrayShellEvent::Quit);
            }
            TrayAction::PlayPause | TrayAction::Previous | TrayAction::Next | TrayAction::Like => {}
        }
        (self.on_action)(action);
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
        }
    }

    fn publish(&self, next: TrayStatus) {
        if self.slice.get() != next {
            self.slice.set(next);
        }
    }
}
