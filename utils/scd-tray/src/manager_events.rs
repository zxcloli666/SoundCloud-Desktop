use std::sync::PoisonError;

use crate::action::{LeftClickAction, PopoverTrigger, TrayAction, TrayAnchor, TrayShellEvent};
use crate::driver::RawTrayEvent;
use crate::manager::Manager;
use crate::menu_panel::MenuPanelHandle;
use crate::popover::{Point, Screen, ToggleDecision};
use crate::rpc::OpenRouteArgs;

impl Manager {
    pub(crate) fn show_window(&self) {
        let _ = self.shell_tx.send(TrayShellEvent::ShowWindow);
    }

    pub(crate) fn toggle_popover(&self) {
        self.flip_popover_open();
        let anchor = TrayAnchor {
            cursor_x: None,
            cursor_y: None,
            rect: self.driver.icon_rect(),
        };
        self.popover_event.emit(&anchor);
        let _ = self.shell_tx.send(TrayShellEvent::TogglePopover {
            anchor,
            trigger: PopoverTrigger::Menu,
        });
        (self.on_action)(TrayAction::ToggleMiniPlayer);
    }

    pub(crate) fn hide_popover(&self) {
        self.set_popover_open(false);
        let _ = self.shell_tx.send(TrayShellEvent::HidePopover);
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

    pub(crate) fn open_route(&self, route: String) {
        self.hide_menu_panel();
        self.navigate_event.emit(&OpenRouteArgs {
            route: route.clone(),
        });
        let _ = self.shell_tx.send(TrayShellEvent::ShowWindow);
        let _ = self.shell_tx.send(TrayShellEvent::Navigate { route });
    }

    pub(crate) fn quit(&self) {
        self.hide_menu_panel();
        self.popover.persist();
        let _ = self.shell_tx.send(TrayShellEvent::Quit);
        (self.on_action)(TrayAction::Quit);
    }

    pub(crate) fn start_popover_drag(&self) {
        let _ = self.shell_tx.send(TrayShellEvent::StartPopoverDrag);
    }

    pub(crate) fn report_popover_dpr(&self, dpr: f64) {
        let _ = self.shell_tx.send(TrayShellEvent::PopoverDpr { dpr });
    }

    pub(crate) fn decide_popover_toggle(
        &self,
        visible: bool,
        anchor: &TrayAnchor,
        trigger: PopoverTrigger,
        screens: &[Screen],
        primary_index: Option<usize>,
    ) -> ToggleDecision {
        self.popover
            .decide_toggle(visible, anchor, trigger, screens, primary_index)
    }

    pub(crate) fn place_popover(
        &self,
        anchor: &TrayAnchor,
        screens: &[Screen],
        primary_index: Option<usize>,
    ) -> Option<Point> {
        self.popover.place_for_show(anchor, screens, primary_index)
    }

    pub(crate) fn mark_popover_hidden(&self) {
        self.set_popover_open(false);
        self.popover.mark_hidden();
    }

    pub(crate) fn record_popover_move(&self, point: Point) {
        self.popover.record_move(point);
    }

    pub(crate) fn persist_popover_position(&self) {
        self.popover.persist();
    }

    pub(crate) fn handle_raw(&self, event: RawTrayEvent) {
        match event {
            RawTrayEvent::Menu(item) => {
                if let Some(action) = item.action() {
                    self.trigger_action_with(action, None, PopoverTrigger::Menu);
                }
            }
            RawTrayEvent::LeftClick { cursor, rect } => {
                let action = self
                    .state
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .left_click;
                match action {
                    LeftClickAction::ShowWindow => self.trigger_action_with(
                        TrayAction::ShowWindow,
                        None,
                        PopoverTrigger::Click,
                    ),
                    LeftClickAction::MiniPlayer => {
                        let anchor = TrayAnchor {
                            cursor_x: cursor.map(|point| point.0),
                            cursor_y: cursor.map(|point| point.1),
                            rect: rect.or_else(|| self.driver.icon_rect()),
                        };
                        self.trigger_action_with(
                            TrayAction::ToggleMiniPlayer,
                            Some(anchor),
                            PopoverTrigger::Click,
                        );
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
        self.trigger_action_with(action, anchor, PopoverTrigger::Menu);
    }

    fn trigger_action_with(
        &self,
        action: TrayAction,
        anchor: Option<TrayAnchor>,
        trigger: PopoverTrigger,
    ) {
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
                let _ = self
                    .shell_tx
                    .send(TrayShellEvent::TogglePopover { anchor, trigger });
            }
            TrayAction::OpenSettings | TrayAction::OpenUpdate => {
                self.open_route("settings".to_owned());
                return;
            }
            TrayAction::OpenDownloads => {
                self.open_route("downloads".to_owned());
                return;
            }
            TrayAction::OpenSync => {
                self.open_route("library".to_owned());
                return;
            }
            TrayAction::OpenRoom => {
                self.open_route("rooms".to_owned());
                return;
            }
            TrayAction::Quit => {
                self.hide_menu_panel();
                self.popover.persist();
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
