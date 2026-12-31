use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum HotkeyAction {
    #[serde(alias = "playPause")]
    PlayPause,
    Next,
    Prev,
    #[serde(alias = "volumeUp")]
    VolumeUp,
    #[serde(alias = "volumeDown")]
    VolumeDown,
    Mute,
    Like,
    Dislike,
    AddToPlaylist,
    #[serde(alias = "seekForward")]
    SeekForward,
    #[serde(alias = "seekBack")]
    SeekBack,
    #[serde(alias = "miniPlayerToggle")]
    MiniPlayerToggle,
    #[serde(alias = "miniPlayerMode")]
    MiniPlayerMode,
    #[serde(alias = "miniPlayerClickThrough")]
    MiniPlayerClickThrough,
    Equalizer,
}

impl HotkeyAction {
    pub const ALL: [HotkeyAction; 15] = [
        HotkeyAction::PlayPause,
        HotkeyAction::Next,
        HotkeyAction::Prev,
        HotkeyAction::VolumeUp,
        HotkeyAction::VolumeDown,
        HotkeyAction::Mute,
        HotkeyAction::Like,
        HotkeyAction::Dislike,
        HotkeyAction::AddToPlaylist,
        HotkeyAction::SeekForward,
        HotkeyAction::SeekBack,
        HotkeyAction::MiniPlayerToggle,
        HotkeyAction::MiniPlayerMode,
        HotkeyAction::MiniPlayerClickThrough,
        HotkeyAction::Equalizer,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::PlayPause => "play_pause",
            Self::Next => "next",
            Self::Prev => "prev",
            Self::VolumeUp => "volume_up",
            Self::VolumeDown => "volume_down",
            Self::Mute => "mute",
            Self::Like => "like",
            Self::Dislike => "dislike",
            Self::AddToPlaylist => "add_to_playlist",
            Self::SeekForward => "seek_forward",
            Self::SeekBack => "seek_back",
            Self::MiniPlayerToggle => "mini_player_toggle",
            Self::MiniPlayerMode => "mini_player_mode",
            Self::MiniPlayerClickThrough => "mini_player_click_through",
            Self::Equalizer => "equalizer",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case", default)]
pub struct GlobalHotkeys {
    #[serde(alias = "playPause")]
    pub play_pause: String,
    pub next: String,
    pub prev: String,
    #[serde(alias = "volumeUp")]
    pub volume_up: String,
    #[serde(alias = "volumeDown")]
    pub volume_down: String,
    pub mute: String,
    pub like: String,
    pub dislike: String,
    pub add_to_playlist: String,
    #[serde(alias = "seekForward")]
    pub seek_forward: String,
    #[serde(alias = "seekBack")]
    pub seek_back: String,
    #[serde(alias = "miniPlayerToggle")]
    pub mini_player_toggle: String,
    #[serde(alias = "miniPlayerMode")]
    pub mini_player_mode: String,
    #[serde(alias = "miniPlayerClickThrough")]
    pub mini_player_click_through: String,
    pub equalizer: String,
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
            dislike: String::new(),
            add_to_playlist: String::new(),
            seek_forward: String::new(),
            seek_back: String::new(),
            mini_player_toggle: "Control+Alt+Shift+KeyM".to_owned(),
            mini_player_mode: "Control+Alt+Shift+KeyG".to_owned(),
            mini_player_click_through: DEFAULT_MINI_PLAYER_CLICK_THROUGH.to_owned(),
            equalizer: String::new(),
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
            HotkeyAction::Dislike => &self.dislike,
            HotkeyAction::AddToPlaylist => &self.add_to_playlist,
            HotkeyAction::SeekForward => &self.seek_forward,
            HotkeyAction::SeekBack => &self.seek_back,
            HotkeyAction::MiniPlayerToggle => &self.mini_player_toggle,
            HotkeyAction::MiniPlayerMode => &self.mini_player_mode,
            HotkeyAction::MiniPlayerClickThrough => &self.mini_player_click_through,
            HotkeyAction::Equalizer => &self.equalizer,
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
            HotkeyAction::Dislike => &mut self.dislike,
            HotkeyAction::AddToPlaylist => &mut self.add_to_playlist,
            HotkeyAction::SeekForward => &mut self.seek_forward,
            HotkeyAction::SeekBack => &mut self.seek_back,
            HotkeyAction::MiniPlayerToggle => &mut self.mini_player_toggle,
            HotkeyAction::MiniPlayerMode => &mut self.mini_player_mode,
            HotkeyAction::MiniPlayerClickThrough => &mut self.mini_player_click_through,
            HotkeyAction::Equalizer => &mut self.equalizer,
        }
    }

    pub fn trim(&mut self) {
        for action in HotkeyAction::ALL {
            let slot = self.slot(action);
            *slot = slot.trim().to_owned();
        }
    }
}
