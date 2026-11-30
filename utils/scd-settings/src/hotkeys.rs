use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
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
}

impl HotkeyAction {
    pub const ALL: [HotkeyAction; 9] = [
        HotkeyAction::PlayPause,
        HotkeyAction::Next,
        HotkeyAction::Prev,
        HotkeyAction::VolumeUp,
        HotkeyAction::VolumeDown,
        HotkeyAction::Mute,
        HotkeyAction::Like,
        HotkeyAction::SeekForward,
        HotkeyAction::SeekBack,
    ];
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
}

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
        }
    }
}

impl GlobalHotkeys {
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
        }
    }

    pub fn trim(&mut self) {
        for action in HotkeyAction::ALL {
            let slot = self.slot(action);
            *slot = slot.trim().to_owned();
        }
    }
}
