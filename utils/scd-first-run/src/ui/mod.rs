#[cfg(target_os = "linux")]
pub mod appimage_loop;
pub mod appimage_scene;
#[cfg(target_os = "macos")]
pub mod mac_loop;
pub mod mac_scene;
pub mod mac_states;
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub mod window;

pub const MAC_DLG_WIDTH: f32 = 384.0;
pub const MAC_DLG_HEIGHT: f32 = 292.0;
pub const DLG_RADIUS: f32 = 16.0;

pub const APPIMAGE_DLG_WIDTH: f32 = 472.0;
pub const APPIMAGE_DLG_HEIGHT: f32 = 224.0;
pub const APPIMAGE_RADIUS: f32 = 13.0;

use std::time::Duration;

use sc_i18n::Lang;
use scd_native_ui::{FocusGroup, FocusOutcome, FocusState};
use scd_paint::{InteractionState, LayerId, Scene};
use scd_surface::{A11yAction, KeyCode, PointerButton, SurfaceInput, apply_input_to_scene};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MoveDialogScreen {
    Prompt {
        origin_label: String,
        needs_admin: bool,
        dont_ask_again: bool,
    },
    Moving {
        stage_label: String,
        percent: u8,
    },
    Error {
        detail: String,
        dont_ask_again: bool,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoveDialogModel {
    pub lang: Lang,
    pub screen: MoveDialogScreen,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppImageDialogScreen {
    Prompt,
    Error { detail: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppImageDialogModel {
    pub lang: Lang,
    pub display_desktop_path: String,
    pub screen: AppImageDialogScreen,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DialogAction {
    DragWindow,
    NotNow,
    MoveNow,
    ToggleDontAsk,
    DontAskAndClose,
    AddAppImage,
}

#[derive(Debug, Default)]
pub struct DialogController {
    interaction: InteractionState,
    focus: FocusState,
    focus_groups: Vec<FocusGroup>,
}

impl DialogController {
    pub fn interaction(&self) -> &InteractionState {
        &self.interaction
    }

    pub fn focused(&self) -> Option<&LayerId> {
        self.focus.focused()
    }

    pub fn focus_visible(&self) -> bool {
        self.focus.is_keyboard_visible()
    }

    pub fn set_focus_groups(&mut self, groups: Vec<FocusGroup>) {
        self.focus_groups = groups;
        self.focus.prune(&self.focus_groups);
    }

    pub fn handle_input(
        &mut self,
        scene: &Scene,
        input: &SurfaceInput,
    ) -> (bool, Option<DialogAction>) {
        match input {
            SurfaceInput::PointerDown {
                button: PointerButton::Left,
                ..
            } => {
                let mut changed = self.focus.clear_visible_ring();
                let out = apply_input_to_scene(scene, Duration::ZERO, &mut self.interaction, input);
                changed |= out.state_changed;
                if self.interaction.pressed.is_none() {
                    return (changed, Some(DialogAction::DragWindow));
                }
                (changed, None)
            }
            SurfaceInput::PointerMove { .. } | SurfaceInput::PointerLeave => {
                let out = apply_input_to_scene(scene, Duration::ZERO, &mut self.interaction, input);
                (out.state_changed, None)
            }
            SurfaceInput::PointerUp {
                button: PointerButton::Left,
                ..
            } => {
                let out = apply_input_to_scene(scene, Duration::ZERO, &mut self.interaction, input);
                let action = out
                    .clicked
                    .as_ref()
                    .and_then(|id| map_layer_action(id.as_str()));
                (out.state_changed, action)
            }
            SurfaceInput::KeyDown { key, modifiers, .. } => self.handle_key(*key, modifiers.shift),
            SurfaceInput::CloseRequested => (false, Some(DialogAction::NotNow)),
            _ => (false, None),
        }
    }

    pub fn handle_a11y(&mut self, action: &A11yAction) -> (bool, Option<DialogAction>) {
        match action {
            A11yAction::Click(id) => (false, map_layer_action(id.as_str())),
            A11yAction::Focus(id) => (self.focus.set_focused(Some(id.clone()), true), None),
        }
    }

    fn handle_key(&mut self, key: KeyCode, shift: bool) -> (bool, Option<DialogAction>) {
        match self.focus.handle_key(key, shift, &self.focus_groups) {
            FocusOutcome::None => (false, None),
            FocusOutcome::Moved(_) => (true, None),
            FocusOutcome::Activate(id) => (false, map_layer_action(id.as_str())),
            FocusOutcome::Escape => (false, Some(DialogAction::NotNow)),
        }
    }
}

pub fn map_layer_action(id: &str) -> Option<DialogAction> {
    match id {
        "btn-not-now" | "btn-close-x" => Some(DialogAction::NotNow),
        "btn-move" | "btn-retry" => Some(DialogAction::MoveNow),
        "opt-dont-ask" => Some(DialogAction::ToggleDontAsk),
        "btn-dont-ask" => Some(DialogAction::DontAskAndClose),
        "btn-add" => Some(DialogAction::AddAppImage),
        _ => None,
    }
}
