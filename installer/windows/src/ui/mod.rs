pub mod rail;
pub mod setup_done;
pub mod setup_error;
#[cfg(windows)]
mod setup_loop;
pub mod setup_passive;
pub mod setup_progress;
pub mod setup_scene;
#[cfg(windows)]
mod setup_state;
pub mod setup_welcome;
pub mod steps;
#[cfg(windows)]
mod uninstall_loop;
pub mod uninstall_scene;
pub mod uninstall_states;
#[cfg(windows)]
pub mod window;

pub const WIN_WIDTH: f32 = 640.0;
pub const WIN_HEIGHT: f32 = 400.0;
pub const RAIL_WIDTH: f32 = 224.0;
pub const SHELL_RADIUS: f32 = 12.0;

pub const PASSIVE_WIDTH: f32 = 440.0;
pub const PASSIVE_HEIGHT: f32 = 148.0;

use std::time::Duration;

use sc_i18n::Lang;
use scd_native_ui::{FocusGroup, FocusOutcome, FocusState};
use scd_paint::{InteractionState, LayerId, Scene};
use scd_surface::{A11yAction, KeyCode, PointerButton, SurfaceInput, apply_input_to_scene};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskStatus {
    Queued,
    Active,
    Done,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskRow {
    pub label: String,
    pub detail: String,
    pub status: TaskStatus,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SetupScreen {
    Welcome {
        install_dir: String,
        desktop_shortcut: bool,
        start_with_windows: bool,
        required_bytes: u64,
    },
    Progress {
        stage_label: String,
        percent: u8,
        current_file: String,
        done_bytes: u64,
        total_bytes: u64,
        install_dir: String,
        tasks: Vec<TaskRow>,
        is_update: bool,
    },
    Done {
        install_dir: String,
        desktop_shortcut: bool,
        start_with_windows: bool,
        elapsed_secs: f32,
    },
    Error {
        title: String,
        subtitle: String,
        detail: String,
        show_guide: bool,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct SetupModel {
    pub lang: Lang,
    pub version: String,
    pub arch: String,
    pub screen: SetupScreen,
}

#[derive(Debug, Clone, PartialEq)]
pub enum UninstallScreen {
    Confirm {
        install_dir: String,
        app_bytes: u64,
        data_bytes: u64,
        keep_data: bool,
    },
    Progress {
        stage_label: String,
        percent: u8,
        install_dir: String,
    },
    Done {
        kept_data: bool,
    },
    Error {
        detail: String,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct UninstallModel {
    pub lang: Lang,
    pub version: String,
    pub screen: UninstallScreen,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UiAction {
    Minimize,
    Close,
    DragWindow,
    BrowseFolder,
    ToggleDesktopShortcut,
    ToggleStartWithWindows,
    StartInstall,
    LaunchApp,
    OpenGuide,
    RetryInstall,
    ToggleKeepData,
    StartUninstall,
}

#[derive(Debug, Default)]
pub struct UiController {
    interaction: InteractionState,
    focus: FocusState,
    focus_groups: Vec<FocusGroup>,
}

impl UiController {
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
    ) -> (bool, Option<UiAction>) {
        match input {
            SurfaceInput::PointerDown {
                x,
                y,
                button: PointerButton::Left,
            } => {
                let mut changed = self.focus.clear_visible_ring();
                let out = apply_input_to_scene(scene, Duration::ZERO, &mut self.interaction, input);
                changed |= out.state_changed;
                if self.interaction.pressed.is_none() && *y <= 46.0 && *x < 556.0 {
                    return (changed, Some(UiAction::DragWindow));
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
            SurfaceInput::CloseRequested => (false, Some(UiAction::Close)),
            _ => (false, None),
        }
    }

    pub fn handle_a11y(&mut self, action: &A11yAction) -> (bool, Option<UiAction>) {
        match action {
            A11yAction::Click(id) => (false, map_layer_action(id.as_str())),
            A11yAction::Focus(id) => (self.focus.set_focused(Some(id.clone()), true), None),
        }
    }

    fn handle_key(&mut self, key: KeyCode, shift: bool) -> (bool, Option<UiAction>) {
        match self.focus.handle_key(key, shift, &self.focus_groups) {
            FocusOutcome::None => (false, None),
            FocusOutcome::Moved(_) => (true, None),
            FocusOutcome::Activate(id) => (false, map_layer_action(id.as_str())),
            FocusOutcome::Escape => (false, Some(UiAction::Close)),
        }
    }
}

pub fn map_layer_action(id: &str) -> Option<UiAction> {
    match id {
        "chrome-min" => Some(UiAction::Minimize),
        "chrome-close" | "btn-cancel" | "btn-close" => Some(UiAction::Close),
        "btn-browse" | "path-box" => Some(UiAction::BrowseFolder),
        "opt-desktop" => Some(UiAction::ToggleDesktopShortcut),
        "opt-autostart" => Some(UiAction::ToggleStartWithWindows),
        "btn-install" => Some(UiAction::StartInstall),
        "btn-launch" => Some(UiAction::LaunchApp),
        "btn-guide" => Some(UiAction::OpenGuide),
        "btn-retry" => Some(UiAction::RetryInstall),
        "opt-keep-data" => Some(UiAction::ToggleKeepData),
        "btn-uninstall" => Some(UiAction::StartUninstall),
        _ => None,
    }
}
