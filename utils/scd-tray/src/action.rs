use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::menu::MenuQuality;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum TrayAction {
    ShowWindow,
    ToggleMiniPlayer,
    PlayPause,
    Previous,
    Next,
    Like,
    SetQuality(MenuQuality),
    OpenSettings,
    OpenUpdate,
    OpenDownloads,
    OpenSync,
    OpenRoom,
    CancelSleep,
    Quit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum LeftClickAction {
    #[default]
    MiniPlayer,
    ShowWindow,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum ClosePreference {
    Ask,
    #[default]
    Tray,
    Quit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum ClosePromptAction {
    Tray,
    Quit,
}

impl ClosePromptAction {
    pub const fn preference(self) -> ClosePreference {
        match self {
            Self::Tray => ClosePreference::Tray,
            Self::Quit => ClosePreference::Quit,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CloseSaveFailedNotice {
    pub reason: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum CloseDecision {
    Ask,
    HideToTray,
    Quit,
}

pub fn decide_close(preference: ClosePreference, tray_available: bool) -> CloseDecision {
    match preference {
        ClosePreference::Quit => CloseDecision::Quit,
        ClosePreference::Tray if tray_available => CloseDecision::HideToTray,
        ClosePreference::Ask if tray_available => CloseDecision::Ask,
        ClosePreference::Tray | ClosePreference::Ask => CloseDecision::Quit,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TrayRect {
    pub x: f64,
    pub y: f64,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(optional_fields = nullable)]
pub struct TrayAnchor {
    pub cursor_x: Option<f64>,
    pub cursor_y: Option<f64>,
    pub rect: Option<TrayRect>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum PopoverTrigger {
    Click,
    Menu,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum TrayShellEvent {
    ShowWindow,
    HideWindow,
    TogglePopover {
        anchor: TrayAnchor,
        trigger: PopoverTrigger,
    },
    HidePopover,
    ToggleMenu {
        anchor: TrayAnchor,
    },
    HideMenu,
    Navigate {
        route: String,
    },
    StartPopoverDrag,
    PopoverDpr {
        dpr: f64,
    },
    AskClose,
    Quit,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn close_policy_respects_preference_and_tray_availability() {
        assert_eq!(
            decide_close(ClosePreference::Tray, true),
            CloseDecision::HideToTray
        );
        assert_eq!(
            decide_close(ClosePreference::Tray, false),
            CloseDecision::Quit
        );
        assert_eq!(decide_close(ClosePreference::Ask, true), CloseDecision::Ask);
        assert_eq!(
            decide_close(ClosePreference::Ask, false),
            CloseDecision::Quit
        );
        assert_eq!(
            decide_close(ClosePreference::Quit, true),
            CloseDecision::Quit
        );
        assert_eq!(
            decide_close(ClosePreference::Quit, false),
            CloseDecision::Quit
        );
    }
}
