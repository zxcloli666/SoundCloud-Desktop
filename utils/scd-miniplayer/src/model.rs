use sc_i18n::Lang;
use scd_paint::Color;
use scd_settings::PerfMode;
pub use scd_settings::{MiniPlayerGameLook, MiniPlayerMode};
use scd_themes::fonts::FontSlice;
use scd_themes::look::LookSlice;

use crate::slots::LayoutVariant;

pub const BACKDROP_BLUR_MIN_ALPHA: f32 = 0.35;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RepeatMode {
    #[default]
    Off,
    One,
    All,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusLed {
    Idle,
    Live,
    Loading,
    Offline,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QualityBadge {
    Accent(String),
    Neutral(String),
    Offline(String),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AbLoop {
    pub a: f64,
    pub b: Option<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MiniTrack {
    pub urn: String,
    pub title: String,
    pub artist: String,
    pub cover_url: Option<String>,
    pub is_local: bool,
    pub playing: bool,
    pub loading: bool,
    pub liked: bool,
    pub superliked: bool,
    pub disliked: bool,
    pub position_sec: f64,
    pub duration_sec: f64,
    pub rate: f64,
    pub ab_loop: Option<AbLoop>,
    pub quality: Option<QualityBadge>,
    pub waveform_bars: Vec<f32>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpNextTrack {
    pub urn: String,
    pub title: String,
    pub artist: String,
    pub cover_url: Option<String>,
    pub is_loop: bool,
    pub queue_index: Option<usize>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MiniPlayerModel {
    pub lang: Lang,
    pub logged_in: bool,
    pub offline: bool,
    pub mode: MiniPlayerMode,
    pub game_look: MiniPlayerGameLook,
    pub game_animations: bool,
    pub click_through: bool,
    pub hide_click_through_border: bool,
    pub click_through_hotkey: String,
    pub on_top_available: bool,
    pub on_top_unavailable_reason: Option<String>,
    pub show_remaining: bool,
    pub shuffle: bool,
    pub repeat: RepeatMode,
    pub volume: u8,
    pub volume_boost_200: bool,
    pub karaoke_enabled: bool,
    pub lyric_line: Option<String>,
    pub track: Option<MiniTrack>,
    pub up_next: Option<UpNextTrack>,
    pub up_next_count: usize,
    pub aura_color: Option<Color>,
    pub aura_secondary: Option<Color>,
    pub opacity: Option<f64>,
    pub stock_opacity: f64,
    pub solid: bool,
    pub perf_mode: PerfMode,
    pub look: LookSlice,
    pub font: FontSlice,
    pub active_theme_id: Option<String>,
}

impl MiniPlayerModel {
    pub fn max_volume(&self) -> u8 {
        if self.volume_boost_200 { 200 } else { 150 }
    }
    pub fn layout_variant(&self) -> LayoutVariant {
        match (self.mode, self.game_look) {
            (MiniPlayerMode::Normal, _) => LayoutVariant::Normal,
            (MiniPlayerMode::Game, MiniPlayerGameLook::Compact) => LayoutVariant::GameCompact,
            (MiniPlayerMode::Game, MiniPlayerGameLook::Full) => LayoutVariant::GameFull,
        }
    }

    pub fn animations_allowed(&self) -> bool {
        if self.perf_mode == PerfMode::Light {
            return false;
        }
        match self.mode {
            MiniPlayerMode::Normal => true,
            MiniPlayerMode::Game => self.game_animations,
        }
    }

    pub fn is_clock_ticking(&self) -> bool {
        self.logged_in && self.track.as_ref().is_some_and(|t| t.playing)
    }

    pub fn status_led(&self) -> StatusLed {
        if self.offline {
            return StatusLed::Offline;
        }
        let Some(track) = &self.track else {
            return StatusLed::Idle;
        };
        if track.loading {
            StatusLed::Loading
        } else if track.playing {
            StatusLed::Live
        } else {
            StatusLed::Idle
        }
    }

    pub fn effective_alpha(&self) -> f32 {
        if self.solid {
            return 1.0;
        }
        let stock = self.stock_opacity.clamp(0.0, 1.0);
        let raw = self.opacity.unwrap_or(stock).clamp(0.0, 1.0);
        raw as f32
    }

    pub fn wants_backdrop_blur(&self) -> bool {
        !self.solid && self.effective_alpha() >= BACKDROP_BLUR_MIN_ALPHA
    }

    pub fn chrome_fade(&self) -> f32 {
        if self.solid {
            return 1.0;
        }
        (self.effective_alpha() / BACKDROP_BLUR_MIN_ALPHA).clamp(0.0, 1.0)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum MiniPlayerAction {
    TogglePlay,
    Prev,
    Next,
    Seek(f64),
    ToggleShuffle,
    ToggleRepeat,
    SetVolume(u8),
    ToggleMute,
    ResetVolume,
    ToggleLike {
        urn: String,
        on: bool,
    },
    ToggleSuperlike {
        urn: String,
        on: bool,
    },
    ToggleDislike {
        urn: String,
        on: bool,
    },
    OpenPlaylistPicker {
        urn: String,
    },
    PlayUpNext {
        is_loop: bool,
        queue_index: Option<usize>,
    },
    PlayMyWave,
    OpenMainWindow,
    Close,
    ToggleGameMode,
    EnableClickThrough,
    StartWindowDrag,
}

pub fn format_hotkey_caps(raw: &str, is_macos: bool) -> Vec<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }
    trimmed
        .split('+')
        .filter(|part| !part.is_empty())
        .map(|part| match part {
            "Control" => {
                if is_macos {
                    "⌃".to_owned()
                } else {
                    "Ctrl".to_owned()
                }
            }
            "Alt" => {
                if is_macos {
                    "⌥".to_owned()
                } else {
                    "Alt".to_owned()
                }
            }
            "Shift" => {
                if is_macos {
                    "⇧".to_owned()
                } else {
                    "Shift".to_owned()
                }
            }
            "Super" => {
                if is_macos {
                    "⌘".to_owned()
                } else {
                    "Win".to_owned()
                }
            }
            other => format_key_code(other),
        })
        .collect()
}

fn format_key_code(code: &str) -> String {
    if let Some(letter) = code.strip_prefix("Key") {
        return letter.to_owned();
    }
    if let Some(digit) = code.strip_prefix("Digit") {
        return digit.to_owned();
    }
    match code {
        "ArrowUp" => "↑".to_owned(),
        "ArrowDown" => "↓".to_owned(),
        "ArrowLeft" => "←".to_owned(),
        "ArrowRight" => "→".to_owned(),
        "Space" => "Space".to_owned(),
        "BracketLeft" => "[".to_owned(),
        "BracketRight" => "]".to_owned(),
        "Backslash" => "\\".to_owned(),
        "Semicolon" => ";".to_owned(),
        "Quote" => "'".to_owned(),
        "Comma" => ",".to_owned(),
        "Period" => ".".to_owned(),
        "Slash" => "/".to_owned(),
        "Backquote" => "`".to_owned(),
        "Minus" => "-".to_owned(),
        "Equal" => "=".to_owned(),
        other => other.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::format_hotkey_caps;

    #[test]
    fn formats_right_hand_and_punctuation_hotkeys() {
        assert_eq!(format_hotkey_caps("Alt+Super+KeyK", true), ["⌥", "⌘", "K"]);
        assert_eq!(
            format_hotkey_caps("Control+Alt+KeyK", false),
            ["Ctrl", "Alt", "K"]
        );
        assert_eq!(format_hotkey_caps("Alt+Super+Quote", true), ["⌥", "⌘", "'"]);
        assert_eq!(
            format_hotkey_caps("Control+Alt+Semicolon", false),
            ["Ctrl", "Alt", ";"]
        );
    }
}
