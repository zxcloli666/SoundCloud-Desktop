use std::sync::PoisonError;

use crate::action::{LeftClickAction, PopoverTrigger, TrayAction, TrayAnchor, TrayShellEvent};
use crate::driver::RawTrayEvent;
use crate::manager::Manager;
use crate::popover::{Point, Screen, ToggleDecision};

impl Manager {
    pub(crate) fn show_window(&self) {
        let _ = self.shell_tx.send(TrayShellEvent::ShowWindow);
    }

    pub(crate) fn hide_popover(&self) {
        let _ = self.shell_tx.send(TrayShellEvent::HidePopover);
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
                self.trigger_action_with(item.action(), None, PopoverTrigger::Menu)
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
            TrayAction::Quit => {
                self.popover.persist();
                let _ = self.shell_tx.send(TrayShellEvent::Quit);
            }
            TrayAction::PlayPause | TrayAction::Previous | TrayAction::Next | TrayAction::Like => {}
        }
        (self.on_action)(action);
    }
}
