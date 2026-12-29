use sc_i18n::Lang;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::action::TrayAction;

pub use crate::menu_build::build_menu;
pub use crate::menu_diff::diff_menu;

const TOOLTIP_UTF16_LIMIT: usize = 120;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum MenuQuality {
    #[default]
    Auto,
    Sq,
    Hq,
    Uq,
}

impl MenuQuality {
    pub const ALL: [Self; 4] = [Self::Auto, Self::Sq, Self::Hq, Self::Uq];

    pub fn index(self) -> usize {
        match self {
            Self::Auto => 0,
            Self::Sq => 1,
            Self::Hq => 2,
            Self::Uq => 3,
        }
    }

    pub fn from_index(index: usize) -> Option<Self> {
        Self::ALL.get(index).copied()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MenuItemId {
    Status,
    NowPlaying,
    PlayPause,
    Prev,
    Next,
    Like,
    Download,
    Sync,
    Sleep,
    Room,
    Quality,
    QualityAuto,
    QualitySq,
    QualityHq,
    QualityUq,
    Show,
    Mini,
    Settings,
    Quit,
}

impl MenuItemId {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Status => "status",
            Self::NowPlaying => "now_playing",
            Self::PlayPause => "play_pause",
            Self::Prev => "prev",
            Self::Next => "next",
            Self::Like => "like",
            Self::Download => "download",
            Self::Sync => "sync",
            Self::Sleep => "sleep",
            Self::Room => "room",
            Self::Quality => "quality",
            Self::QualityAuto => "quality_auto",
            Self::QualitySq => "quality_sq",
            Self::QualityHq => "quality_hq",
            Self::QualityUq => "quality_uq",
            Self::Show => "show",
            Self::Mini => "mini",
            Self::Settings => "settings",
            Self::Quit => "quit",
        }
    }

    pub fn from_id(raw: &str) -> Option<Self> {
        match raw {
            "status" => Some(Self::Status),
            "now_playing" => Some(Self::NowPlaying),
            "play_pause" => Some(Self::PlayPause),
            "prev" => Some(Self::Prev),
            "next" => Some(Self::Next),
            "like" => Some(Self::Like),
            "download" => Some(Self::Download),
            "sync" => Some(Self::Sync),
            "sleep" => Some(Self::Sleep),
            "room" => Some(Self::Room),
            "quality" => Some(Self::Quality),
            "quality_auto" => Some(Self::QualityAuto),
            "quality_sq" => Some(Self::QualitySq),
            "quality_hq" => Some(Self::QualityHq),
            "quality_uq" => Some(Self::QualityUq),
            "show" => Some(Self::Show),
            "mini" => Some(Self::Mini),
            "settings" => Some(Self::Settings),
            "quit" => Some(Self::Quit),
            _ => None,
        }
    }

    pub fn action(self) -> Option<TrayAction> {
        match self {
            Self::Status => Some(TrayAction::OpenUpdate),
            Self::NowPlaying | Self::Quality => None,
            Self::Show => Some(TrayAction::ShowWindow),
            Self::Mini => Some(TrayAction::ToggleMiniPlayer),
            Self::Settings => Some(TrayAction::OpenSettings),
            Self::PlayPause => Some(TrayAction::PlayPause),
            Self::Prev => Some(TrayAction::Previous),
            Self::Next => Some(TrayAction::Next),
            Self::Like => Some(TrayAction::Like),
            Self::Download => Some(TrayAction::OpenDownloads),
            Self::Sync => Some(TrayAction::OpenSync),
            Self::Sleep => Some(TrayAction::CancelSleep),
            Self::Room => Some(TrayAction::OpenRoom),
            Self::QualityAuto => Some(TrayAction::SetQuality(MenuQuality::Auto)),
            Self::QualitySq => Some(TrayAction::SetQuality(MenuQuality::Sq)),
            Self::QualityHq => Some(TrayAction::SetQuality(MenuQuality::Hq)),
            Self::QualityUq => Some(TrayAction::SetQuality(MenuQuality::Uq)),
            Self::Quit => Some(TrayAction::Quit),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MenuState {
    pub disable_mini_player: bool,
    pub lang: Lang,
    pub version: String,
    pub offline: bool,
    pub star_days: Option<u32>,
    pub update_version: Option<String>,
    pub now_playing: Option<String>,
    pub has_track: bool,
    pub playing: bool,
    pub liked: bool,
    pub can_like: bool,
    pub download: Option<(u32, u32)>,
    pub sync_pending: Option<u32>,
    pub sync_error: bool,
    pub sleep_minutes: Option<u32>,
    pub sleep_end_of_track: bool,
    pub room: Option<(String, usize)>,
    pub quality: MenuQuality,
    pub uq_allowed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuEntry {
    Action {
        id: MenuItemId,
        label: String,
        enabled: bool,
        visible: bool,
        icon: Option<&'static str>,
    },
    Check {
        id: MenuItemId,
        label: String,
        enabled: bool,
        visible: bool,
        checked: bool,
    },
    Radio {
        id: MenuItemId,
        label: String,
        enabled: bool,
        visible: bool,
        checked: bool,
    },
    Submenu {
        id: MenuItemId,
        label: String,
        enabled: bool,
        visible: bool,
        items: Vec<MenuEntry>,
    },
    Separator,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuChange {
    SetText {
        id: MenuItemId,
        text: String,
    },
    SetEnabled {
        id: MenuItemId,
        enabled: bool,
    },
    SetChecked {
        id: MenuItemId,
        checked: bool,
    },
    SetVisible {
        id: MenuItemId,
        visible: bool,
    },
    SetIcon {
        id: MenuItemId,
        icon: Option<&'static str>,
    },
}

pub fn truncate_chars(text: &str, max_chars: usize) -> String {
    let mut chars = text.chars();
    let kept: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() {
        let mut trimmed: String = kept.chars().take(max_chars.saturating_sub(1)).collect();
        trimmed.push('…');
        trimmed
    } else {
        kept
    }
}

pub fn truncate_tooltip(text: &str) -> String {
    let mut units = 0usize;
    let mut out = String::new();
    let mut truncated = false;
    for ch in text.chars() {
        let next = units + ch.len_utf16();
        if next > TOOLTIP_UTF16_LIMIT - 1 {
            truncated = true;
            break;
        }
        units = next;
        out.push(ch);
    }
    if truncated {
        out.push('…');
    }
    out
}
