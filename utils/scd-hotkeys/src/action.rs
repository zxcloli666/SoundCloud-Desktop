use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum HotkeyAction {
    PlayPause,
    Next,
    Prev,
    VolumeUp,
    VolumeDown,
    Mute,
    Like,
    SeekForward,
    SeekBack,
    MiniPlayerToggle,
    MiniPlayerMode,
    MiniPlayerClickThrough,
}

impl HotkeyAction {
    pub const ALL: [HotkeyAction; 12] = [
        HotkeyAction::PlayPause,
        HotkeyAction::Next,
        HotkeyAction::Prev,
        HotkeyAction::VolumeUp,
        HotkeyAction::VolumeDown,
        HotkeyAction::Mute,
        HotkeyAction::Like,
        HotkeyAction::SeekForward,
        HotkeyAction::SeekBack,
        HotkeyAction::MiniPlayerToggle,
        HotkeyAction::MiniPlayerMode,
        HotkeyAction::MiniPlayerClickThrough,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::PlayPause => "playPause",
            Self::Next => "next",
            Self::Prev => "prev",
            Self::VolumeUp => "volumeUp",
            Self::VolumeDown => "volumeDown",
            Self::Mute => "mute",
            Self::Like => "like",
            Self::SeekForward => "seekForward",
            Self::SeekBack => "seekBack",
            Self::MiniPlayerToggle => "miniPlayerToggle",
            Self::MiniPlayerMode => "miniPlayerMode",
            Self::MiniPlayerClickThrough => "miniPlayerClickThrough",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
pub struct GlobalHotkeys {
    pub play_pause: String,
    pub next: String,
    pub prev: String,
    pub volume_up: String,
    pub volume_down: String,
    pub mute: String,
    pub like: String,
    pub seek_forward: String,
    pub seek_back: String,
    pub mini_player_toggle: String,
    pub mini_player_mode: String,
    pub mini_player_click_through: String,
}

pub const LEGACY_MINI_PLAYER_CLICK_THROUGH: &str = "Control+Alt+Shift+KeyK";

#[cfg(target_os = "macos")]
pub const DEFAULT_MINI_PLAYER_CLICK_THROUGH: &str = "Alt+Super+KeyK";

#[cfg(not(target_os = "macos"))]
pub const DEFAULT_MINI_PLAYER_CLICK_THROUGH: &str = "Control+Alt+KeyK";

impl Default for GlobalHotkeys {
    fn default() -> Self {
        Self {
            play_pause: "Control+Alt+Space".to_owned(),
            next: "Control+Alt+ArrowRight".to_owned(),
            prev: "Control+Alt+ArrowLeft".to_owned(),
            volume_up: "Control+Alt+ArrowUp".to_owned(),
            volume_down: "Control+Alt+ArrowDown".to_owned(),
            mute: String::new(),
            like: String::new(),
            seek_forward: String::new(),
            seek_back: String::new(),
            mini_player_toggle: "Control+Alt+Shift+KeyM".to_owned(),
            mini_player_mode: "Control+Alt+Shift+KeyG".to_owned(),
            mini_player_click_through: DEFAULT_MINI_PLAYER_CLICK_THROUGH.to_owned(),
        }
    }
}

impl GlobalHotkeys {
    pub fn get(&self, action: HotkeyAction) -> &str {
        match action {
            HotkeyAction::PlayPause => &self.play_pause,
            HotkeyAction::Next => &self.next,
            HotkeyAction::Prev => &self.prev,
            HotkeyAction::VolumeUp => &self.volume_up,
            HotkeyAction::VolumeDown => &self.volume_down,
            HotkeyAction::Mute => &self.mute,
            HotkeyAction::Like => &self.like,
            HotkeyAction::SeekForward => &self.seek_forward,
            HotkeyAction::SeekBack => &self.seek_back,
            HotkeyAction::MiniPlayerToggle => &self.mini_player_toggle,
            HotkeyAction::MiniPlayerMode => &self.mini_player_mode,
            HotkeyAction::MiniPlayerClickThrough => &self.mini_player_click_through,
        }
    }

    pub fn slot(&mut self, action: HotkeyAction) -> &mut String {
        match action {
            HotkeyAction::PlayPause => &mut self.play_pause,
            HotkeyAction::Next => &mut self.next,
            HotkeyAction::Prev => &mut self.prev,
            HotkeyAction::VolumeUp => &mut self.volume_up,
            HotkeyAction::VolumeDown => &mut self.volume_down,
            HotkeyAction::Mute => &mut self.mute,
            HotkeyAction::Like => &mut self.like,
            HotkeyAction::SeekForward => &mut self.seek_forward,
            HotkeyAction::SeekBack => &mut self.seek_back,
            HotkeyAction::MiniPlayerToggle => &mut self.mini_player_toggle,
            HotkeyAction::MiniPlayerMode => &mut self.mini_player_mode,
            HotkeyAction::MiniPlayerClickThrough => &mut self.mini_player_click_through,
        }
    }

    pub fn trim(&mut self) {
        for action in HotkeyAction::ALL {
            let slot = self.slot(action);
            *slot = slot.trim().to_owned();
        }
    }
}
