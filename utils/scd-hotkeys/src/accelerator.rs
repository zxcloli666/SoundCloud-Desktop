use std::fmt;

use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::code::{code_name, parse_code};

const MOD_CONTROL: u8 = 1 << 0;
const MOD_ALT: u8 = 1 << 1;
const MOD_SHIFT: u8 = 1 << 2;
const MOD_SUPER: u8 = 1 << 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum ChordProblem {
    #[serde(alias = "needsModifier")]
    NeedsModifier,
    #[serde(alias = "mediaKey")]
    MediaKey,
    Unsupported,
    Reserved,
    Duplicate,
    Invalid,
}

impl fmt::Display for ChordProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NeedsModifier => f.write_str("shortcut needs Control, Alt, or Super"),
            Self::MediaKey => f.write_str("media keys are handled by the system"),
            Self::Unsupported => f.write_str("key is not supported"),
            Self::Reserved => f.write_str("shortcut is reserved by the app"),
            Self::Duplicate => f.write_str("shortcut is already assigned"),
            Self::Invalid => f.write_str("invalid shortcut format"),
        }
    }
}

impl std::error::Error for ChordProblem {}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct DomChord {
    pub code: String,
    #[serde(default)]
    pub ctrl: bool,
    #[serde(default)]
    pub alt: bool,
    #[serde(default)]
    pub shift: bool,
    #[serde(default)]
    pub meta: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Accelerator {
    modifiers: u8,
    code: Code,
}

impl Accelerator {
    pub fn to_hotkey(self) -> HotKey {
        let mut mods = Modifiers::empty();
        if self.modifiers & MOD_CONTROL != 0 {
            mods |= Modifiers::CONTROL;
        }
        if self.modifiers & MOD_ALT != 0 {
            mods |= Modifiers::ALT;
        }
        if self.modifiers & MOD_SHIFT != 0 {
            mods |= Modifiers::SHIFT;
        }
        if self.modifiers & MOD_SUPER != 0 {
            mods |= Modifiers::META;
        }
        HotKey::new((!mods.is_empty()).then_some(mods), self.code)
    }

    pub fn id(self) -> u32 {
        self.to_hotkey().id()
    }

    pub fn code(self) -> Code {
        self.code
    }

    pub fn canonical(self) -> String {
        let mut parts = Vec::with_capacity(5);
        if self.modifiers & MOD_CONTROL != 0 {
            parts.push("Control");
        }
        if self.modifiers & MOD_ALT != 0 {
            parts.push("Alt");
        }
        if self.modifiers & MOD_SHIFT != 0 {
            parts.push("Shift");
        }
        if self.modifiers & MOD_SUPER != 0 {
            parts.push("Super");
        }
        parts.push(code_name(self.code));
        parts.join("+")
    }
}

impl fmt::Display for Accelerator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.canonical())
    }
}

pub fn build_accelerator(chord: &DomChord) -> Result<String, ChordProblem> {
    let code = chord.code.trim();
    if code.is_empty() || is_modifier_code(code) {
        return Err(ChordProblem::Invalid);
    }
    let mut parts = Vec::with_capacity(5);
    if chord.ctrl {
        parts.push("Control");
    }
    if chord.alt {
        parts.push("Alt");
    }
    if chord.shift {
        parts.push("Shift");
    }
    if chord.meta {
        parts.push("Super");
    }
    parts.push(code);
    validate_accelerator(&parts.join("+"))
}

pub fn parse_accelerator(raw: &str) -> Result<Accelerator, ChordProblem> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(ChordProblem::Invalid);
    }
    let parts: Vec<&str> = trimmed.split('+').collect();
    if parts.iter().any(|part| part.is_empty()) {
        return Err(ChordProblem::Invalid);
    }
    let (&key_part, mod_parts) = parts.split_last().ok_or(ChordProblem::Invalid)?;
    let mut modifiers = 0u8;
    for &part in mod_parts {
        let bit = parse_modifier(part).ok_or(ChordProblem::Invalid)?;
        if modifiers & bit != 0 {
            return Err(ChordProblem::Invalid);
        }
        modifiers |= bit;
    }
    if parse_modifier(key_part).is_some() || is_modifier_code(key_part) {
        return Err(ChordProblem::Invalid);
    }
    if is_media_code(key_part) {
        return Err(ChordProblem::MediaKey);
    }
    let code = parse_code(key_part).ok_or(ChordProblem::Unsupported)?;
    if is_reserved(modifiers, code) {
        return Err(ChordProblem::Reserved);
    }
    let strong_modifier = (modifiers & (MOD_CONTROL | MOD_ALT | MOD_SUPER)) != 0;
    if !strong_modifier && !is_extended_function(code) {
        return Err(ChordProblem::NeedsModifier);
    }
    Ok(Accelerator { modifiers, code })
}

pub fn validate_accelerator(raw: &str) -> Result<String, ChordProblem> {
    parse_accelerator(raw).map(Accelerator::canonical)
}

pub fn is_modifier_code(code: &str) -> bool {
    matches!(
        code,
        "ControlLeft"
            | "ControlRight"
            | "AltLeft"
            | "AltRight"
            | "ShiftLeft"
            | "ShiftRight"
            | "MetaLeft"
            | "MetaRight"
            | "OSLeft"
            | "OSRight"
    )
}

pub fn is_media_code(code: &str) -> bool {
    matches!(
        code,
        "MediaPlayPause"
            | "MediaPlay"
            | "MediaPause"
            | "MediaStop"
            | "MediaTrackNext"
            | "MediaTrackPrevious"
            | "AudioVolumeUp"
            | "AudioVolumeDown"
            | "AudioVolumeMute"
    )
}

pub fn is_supported_code(code: &str) -> bool {
    parse_code(code).is_some()
}

fn parse_modifier(token: &str) -> Option<u8> {
    match token {
        "Control" => Some(MOD_CONTROL),
        "Alt" => Some(MOD_ALT),
        "Shift" => Some(MOD_SHIFT),
        "Super" => Some(MOD_SUPER),
        _ => None,
    }
}

fn is_extended_function(code: Code) -> bool {
    matches!(
        code,
        Code::F13
            | Code::F14
            | Code::F15
            | Code::F16
            | Code::F17
            | Code::F18
            | Code::F19
            | Code::F20
            | Code::F21
            | Code::F22
            | Code::F23
            | Code::F24
    )
}

fn is_reserved(modifiers: u8, code: Code) -> bool {
    if matches!(modifiers, MOD_CONTROL | MOD_SUPER) && matches!(code, Code::KeyK | Code::Slash) {
        return true;
    }
    let zoom_mod = matches!(modifiers, MOD_CONTROL | MOD_SUPER)
        || modifiers == (MOD_CONTROL | MOD_SHIFT)
        || modifiers == (MOD_SHIFT | MOD_SUPER);
    zoom_mod
        && matches!(
            code,
            Code::Equal
                | Code::Minus
                | Code::Digit0
                | Code::NumpadAdd
                | Code::NumpadSubtract
                | Code::Numpad0
        )
}
