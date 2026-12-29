use sc_i18n::Lang;
use scd_native_ui::ProgressTone;
use scd_themes::fonts::FontSlice;
use scd_themes::look::LookSlice;

use crate::menu::MenuQuality;

#[derive(Debug, Clone, PartialEq)]
pub enum NativeMenuAction {
    OpenApp,
    InstallUpdate,
    OpenRoute(String),
    PlayMyWave,
    ToggleLike { urn: String, on: bool },
    Prev,
    TogglePlay,
    Next,
    Seek(f64),
    CancelBulk,
    OpenImportDialog,
    CancelImport,
    CancelExport,
    CancelUpload(String),
    RetryUpload(String),
    RetrySync,
    LeaveRoom,
    CancelSleep,
    OpenStar,
    SetQuality(MenuQuality),
    ToggleMiniPlayer,
    Quit,
    Hide,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuActivityKind {
    Bulk,
    Sync,
    Import,
    AutoSync,
    Upload,
    Export,
    Scan,
    Update,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuUpdate {
    pub version: String,
    pub ready: bool,
    pub self_update: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuBadge {
    Accent(String),
    Neutral(String),
    Offline(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct MenuNowPlaying {
    pub urn: String,
    pub title: String,
    pub artist: String,
    pub cover_url: Option<String>,
    pub is_local: bool,
    pub playing: bool,
    pub liked: bool,
    pub badge: Option<MenuBadge>,
    pub position_sec: f64,
    pub duration_sec: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MenuActivityItem {
    pub kind: MenuActivityKind,
    pub id: Option<String>,
    pub title: String,
    pub value_text: Option<String>,
    pub ratio: Option<f32>,
    pub indeterminate: bool,
    pub tone: ProgressTone,
    pub error: bool,
    pub clickable: bool,
    pub can_cancel: bool,
    pub can_retry: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuRoom {
    pub title: String,
    pub online_count: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuSleep {
    pub end_of_track: bool,
    pub ends_at_ms: Option<u64>,
    pub remaining_secs: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub enum MenuStar {
    Active {
        subtitle: String,
        days_short: Option<String>,
        ratio: f32,
        urgent: bool,
    },
    Expired,
    Free {
        trial_days: Option<i64>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct NativeMenuModel {
    pub lang: Lang,
    pub app_version: String,
    pub logged_in: bool,
    pub offline: bool,
    pub app_icon_version: u64,
    pub app_icon_is_default: bool,
    pub update: Option<MenuUpdate>,
    pub now_playing: Option<MenuNowPlaying>,
    pub activities: Vec<MenuActivityItem>,
    pub room: Option<MenuRoom>,
    pub sleep: Option<MenuSleep>,
    pub star: MenuStar,
    pub quality: MenuQuality,
    pub uq_allowed: bool,
    pub disable_mini_player: bool,
    pub mini_player_open: bool,
    pub look: LookSlice,
    pub font: FontSlice,
    pub active_theme_id: Option<String>,
}

impl NativeMenuModel {
    pub fn has_activity_section(&self) -> bool {
        self.logged_in
            && (!self.activities.is_empty() || self.room.is_some() || self.sleep.is_some())
    }

    pub fn is_clock_ticking(&self) -> bool {
        self.logged_in && self.now_playing.as_ref().is_some_and(|n| n.playing)
    }

    pub fn has_live_sleep_timer(&self) -> bool {
        self.logged_in
            && self
                .sleep
                .as_ref()
                .is_some_and(|s| !s.end_of_track && s.ends_at_ms.is_some())
    }
}
