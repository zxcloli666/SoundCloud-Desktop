use std::sync::PoisonError;

use crate::action::{LeftClickAction, TrayAction, TrayAnchor, TrayRect, TrayShellEvent};
use crate::driver::RawTrayEvent;
use crate::manager::Manager;
use crate::menu_panel::MenuPanelHandle;

impl Manager {
    pub(crate) fn icon_rect(&self) -> Option<TrayRect> {
        self.driver.icon_rect()
    }

    pub(crate) fn hide_menu(&self) {
        self.hide_menu_panel();
        let _ = self.shell_tx.send(TrayShellEvent::HideMenu);
    }

    pub(crate) fn attach_menu_panel(&self, panel: Option<MenuPanelHandle>) {
        let dark = self.menu_dark();
        let mut slot = self
            .menu_panel
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if let Some(previous) = slot.take() {
            previous.shutdown();
        }
        if let Some(next) = &panel {
            next.set_dark(dark);
        }
        *slot = panel;
    }

    pub(crate) fn toggle_menu_panel(&self, anchor: TrayAnchor) {
        self.driver.clear_highlight();
        if let Some(panel) = self
            .menu_panel
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
        {
            panel.toggle(anchor);
        }
    }

    pub(crate) fn hide_menu_panel(&self) {
        if let Some(panel) = self
            .menu_panel
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
        {
            panel.hide();
        }
    }

    pub(crate) fn set_menu_height(&self, height: f64) {
        if let Some(panel) = self
            .menu_panel
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
        {
            panel.set_height(height);
        }
    }

    pub(crate) fn set_menu_dark(&self, dark: bool) {
        let changed = {
            let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            let changed = state.menu_dark != dark;
            state.menu_dark = dark;
            changed
        };
        if changed
            && let Some(panel) = self
                .menu_panel
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .as_ref()
        {
            panel.set_dark(dark);
        }
    }

    pub(crate) fn menu_dark(&self) -> bool {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .menu_dark
    }

    pub(crate) fn open_route(&self, route: &str) {
        self.hide_menu_panel();
        let on_route = self
            .on_open_route
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        if let Some(callback) = on_route {
            callback(route);
        }
        let _ = self.shell_tx.send(TrayShellEvent::ShowWindow);
    }

    pub(crate) fn handle_raw(&self, event: RawTrayEvent) {
        match event {
            RawTrayEvent::Menu(item) => {
                if let Some(action) = item.action() {
                    self.trigger_action(action, None);
                }
            }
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
            RawTrayEvent::RightClick { cursor, rect } => {
                self.driver.clear_highlight();
                let anchor = TrayAnchor {
                    cursor_x: cursor.map(|point| point.0),
                    cursor_y: cursor.map(|point| point.1),
                    rect: rect.or_else(|| self.driver.icon_rect()),
                };
                let _ = self.shell_tx.send(TrayShellEvent::ToggleMenu { anchor });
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
                let _ = self
                    .shell_tx
                    .send(TrayShellEvent::ToggleMiniPlayer { anchor });
            }
            TrayAction::OpenSettings | TrayAction::OpenUpdate => {
                self.open_route("settings");
                return;
            }
            TrayAction::OpenDownloads => {
                self.open_route("downloads");
                return;
            }
            TrayAction::OpenSync => {
                self.open_route("library");
                return;
            }
            TrayAction::OpenRoom => {
                self.open_route("rooms");
                return;
            }
            TrayAction::Quit => {
                self.hide_menu_panel();
                let _ = self.shell_tx.send(TrayShellEvent::Quit);
            }
            TrayAction::PlayPause
            | TrayAction::Previous
            | TrayAction::Next
            | TrayAction::Like
            | TrayAction::SetQuality(_)
            | TrayAction::CancelSleep => {}
        }
        (self.on_action)(action);
    }
}
