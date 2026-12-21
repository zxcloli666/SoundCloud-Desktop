use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::action::TrayRect;
use crate::icon::TrayIconImage;
use crate::menu::{MenuChange, MenuItemId, MenuState};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum TrayBackend {
    Native,
    Ksni,
    Unavailable,
}

#[derive(Debug, Clone, PartialEq)]
pub enum RawTrayEvent {
    Menu(MenuItemId),
    LeftClick {
        cursor: Option<(f64, f64)>,
        rect: Option<TrayRect>,
    },
    RightClick {
        cursor: Option<(f64, f64)>,
        rect: Option<TrayRect>,
    },
    AvailabilityChanged {
        available: bool,
        reason: Option<String>,
    },
}

pub trait TrayDriver: Send + Sync {
    fn backend(&self) -> TrayBackend;

    fn available(&self) -> bool;

    fn reason(&self) -> Option<String> {
        None
    }

    fn apply_menu(&self, changes: &[MenuChange]);

    fn sync_menu_state(&self, _state: &MenuState) {}

    fn set_icon(&self, icon: &TrayIconImage);

    fn set_tooltip(&self, tooltip: &str);

    fn set_bar_title(&self, _title: Option<&str>) {}

    fn clear_highlight(&self) {}

    fn icon_rect(&self) -> Option<TrayRect> {
        None
    }

    fn shutdown(&self) {}
}

pub struct UnavailableDriver {
    reason: String,
}

impl UnavailableDriver {
    pub fn new(reason: impl Into<String>) -> Self {
        Self {
            reason: reason.into(),
        }
    }
}

impl TrayDriver for UnavailableDriver {
    fn backend(&self) -> TrayBackend {
        TrayBackend::Unavailable
    }

    fn available(&self) -> bool {
        false
    }

    fn reason(&self) -> Option<String> {
        Some(self.reason.clone())
    }

    fn apply_menu(&self, _changes: &[MenuChange]) {}

    fn set_icon(&self, _icon: &TrayIconImage) {}

    fn set_tooltip(&self, _tooltip: &str) {}
}
