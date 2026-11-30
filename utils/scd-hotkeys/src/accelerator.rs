use std::fmt;

use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

const MOD_CONTROL: u8 = 1 << 0;
const MOD_ALT: u8 = 1 << 1;
const MOD_SHIFT: u8 = 1 << 2;
const MOD_SUPER: u8 = 1 << 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum ChordProblem {
    NeedsModifier,
    MediaKey,
    Unsupported,
    Reserved,
    Invalid,
}

impl fmt::Display for ChordProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NeedsModifier => f.write_str("shortcut needs Control, Alt, or Super"),
            Self::MediaKey => f.write_str("media keys are handled by the system"),
            Self::Unsupported => f.write_str("key is not supported"),
            Self::Reserved => f.write_str("shortcut is reserved by the app"),
            Self::Invalid => f.write_str("invalid shortcut format"),
        }
    }
}

impl std::error::Error for ChordProblem {}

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

fn parse_code(code: &str) -> Option<Code> {
    Some(match code {
        "KeyA" => Code::KeyA,
        "KeyB" => Code::KeyB,
        "KeyC" => Code::KeyC,
        "KeyD" => Code::KeyD,
        "KeyE" => Code::KeyE,
        "KeyF" => Code::KeyF,
        "KeyG" => Code::KeyG,
        "KeyH" => Code::KeyH,
        "KeyI" => Code::KeyI,
        "KeyJ" => Code::KeyJ,
        "KeyK" => Code::KeyK,
        "KeyL" => Code::KeyL,
        "KeyM" => Code::KeyM,
        "KeyN" => Code::KeyN,
        "KeyO" => Code::KeyO,
        "KeyP" => Code::KeyP,
        "KeyQ" => Code::KeyQ,
        "KeyR" => Code::KeyR,
        "KeyS" => Code::KeyS,
        "KeyT" => Code::KeyT,
        "KeyU" => Code::KeyU,
        "KeyV" => Code::KeyV,
        "KeyW" => Code::KeyW,
        "KeyX" => Code::KeyX,
        "KeyY" => Code::KeyY,
        "KeyZ" => Code::KeyZ,
        "Digit0" => Code::Digit0,
        "Digit1" => Code::Digit1,
        "Digit2" => Code::Digit2,
        "Digit3" => Code::Digit3,
        "Digit4" => Code::Digit4,
        "Digit5" => Code::Digit5,
        "Digit6" => Code::Digit6,
        "Digit7" => Code::Digit7,
        "Digit8" => Code::Digit8,
        "Digit9" => Code::Digit9,
        "Numpad0" => Code::Numpad0,
        "Numpad1" => Code::Numpad1,
        "Numpad2" => Code::Numpad2,
        "Numpad3" => Code::Numpad3,
        "Numpad4" => Code::Numpad4,
        "Numpad5" => Code::Numpad5,
        "Numpad6" => Code::Numpad6,
        "Numpad7" => Code::Numpad7,
        "Numpad8" => Code::Numpad8,
        "Numpad9" => Code::Numpad9,
        "F1" => Code::F1,
        "F2" => Code::F2,
        "F3" => Code::F3,
        "F4" => Code::F4,
        "F5" => Code::F5,
        "F6" => Code::F6,
        "F7" => Code::F7,
        "F8" => Code::F8,
        "F9" => Code::F9,
        "F10" => Code::F10,
        "F11" => Code::F11,
        "F12" => Code::F12,
        "F13" => Code::F13,
        "F14" => Code::F14,
        "F15" => Code::F15,
        "F16" => Code::F16,
        "F17" => Code::F17,
        "F18" => Code::F18,
        "F19" => Code::F19,
        "F20" => Code::F20,
        "F21" => Code::F21,
        "F22" => Code::F22,
        "F23" => Code::F23,
        "F24" => Code::F24,
        "Space" => Code::Space,
        "Enter" => Code::Enter,
        "Tab" => Code::Tab,
        "Backspace" => Code::Backspace,
        "Delete" => Code::Delete,
        "Insert" => Code::Insert,
        "Home" => Code::Home,
        "End" => Code::End,
        "PageUp" => Code::PageUp,
        "PageDown" => Code::PageDown,
        "ArrowUp" => Code::ArrowUp,
        "ArrowDown" => Code::ArrowDown,
        "ArrowLeft" => Code::ArrowLeft,
        "ArrowRight" => Code::ArrowRight,
        "Backquote" => Code::Backquote,
        "Minus" => Code::Minus,
        "Equal" => Code::Equal,
        "BracketLeft" => Code::BracketLeft,
        "BracketRight" => Code::BracketRight,
        "Backslash" => Code::Backslash,
        "Semicolon" => Code::Semicolon,
        "Quote" => Code::Quote,
        "Comma" => Code::Comma,
        "Period" => Code::Period,
        "Slash" => Code::Slash,
        "Pause" => Code::Pause,
        "ScrollLock" => Code::ScrollLock,
        "PrintScreen" => Code::PrintScreen,
        "NumpadAdd" => Code::NumpadAdd,
        "NumpadSubtract" => Code::NumpadSubtract,
        "NumpadMultiply" => Code::NumpadMultiply,
        "NumpadDivide" => Code::NumpadDivide,
        "NumpadDecimal" => Code::NumpadDecimal,
        "NumpadEnter" => Code::NumpadEnter,
        _ => return None,
    })
}

fn code_name(code: Code) -> &'static str {
    match code {
        Code::KeyA => "KeyA",
        Code::KeyB => "KeyB",
        Code::KeyC => "KeyC",
        Code::KeyD => "KeyD",
        Code::KeyE => "KeyE",
        Code::KeyF => "KeyF",
        Code::KeyG => "KeyG",
        Code::KeyH => "KeyH",
        Code::KeyI => "KeyI",
        Code::KeyJ => "KeyJ",
        Code::KeyK => "KeyK",
        Code::KeyL => "KeyL",
        Code::KeyM => "KeyM",
        Code::KeyN => "KeyN",
        Code::KeyO => "KeyO",
        Code::KeyP => "KeyP",
        Code::KeyQ => "KeyQ",
        Code::KeyR => "KeyR",
        Code::KeyS => "KeyS",
        Code::KeyT => "KeyT",
        Code::KeyU => "KeyU",
        Code::KeyV => "KeyV",
        Code::KeyW => "KeyW",
        Code::KeyX => "KeyX",
        Code::KeyY => "KeyY",
        Code::KeyZ => "KeyZ",
        Code::Digit0 => "Digit0",
        Code::Digit1 => "Digit1",
        Code::Digit2 => "Digit2",
        Code::Digit3 => "Digit3",
        Code::Digit4 => "Digit4",
        Code::Digit5 => "Digit5",
        Code::Digit6 => "Digit6",
        Code::Digit7 => "Digit7",
        Code::Digit8 => "Digit8",
        Code::Digit9 => "Digit9",
        Code::Numpad0 => "Numpad0",
        Code::Numpad1 => "Numpad1",
        Code::Numpad2 => "Numpad2",
        Code::Numpad3 => "Numpad3",
        Code::Numpad4 => "Numpad4",
        Code::Numpad5 => "Numpad5",
        Code::Numpad6 => "Numpad6",
        Code::Numpad7 => "Numpad7",
        Code::Numpad8 => "Numpad8",
        Code::Numpad9 => "Numpad9",
        Code::F1 => "F1",
        Code::F2 => "F2",
        Code::F3 => "F3",
        Code::F4 => "F4",
        Code::F5 => "F5",
        Code::F6 => "F6",
        Code::F7 => "F7",
        Code::F8 => "F8",
        Code::F9 => "F9",
        Code::F10 => "F10",
        Code::F11 => "F11",
        Code::F12 => "F12",
        Code::F13 => "F13",
        Code::F14 => "F14",
        Code::F15 => "F15",
        Code::F16 => "F16",
        Code::F17 => "F17",
        Code::F18 => "F18",
        Code::F19 => "F19",
        Code::F20 => "F20",
        Code::F21 => "F21",
        Code::F22 => "F22",
        Code::F23 => "F23",
        Code::F24 => "F24",
        Code::Space => "Space",
        Code::Enter => "Enter",
        Code::Tab => "Tab",
        Code::Backspace => "Backspace",
        Code::Delete => "Delete",
        Code::Insert => "Insert",
        Code::Home => "Home",
        Code::End => "End",
        Code::PageUp => "PageUp",
        Code::PageDown => "PageDown",
        Code::ArrowUp => "ArrowUp",
        Code::ArrowDown => "ArrowDown",
        Code::ArrowLeft => "ArrowLeft",
        Code::ArrowRight => "ArrowRight",
        Code::Backquote => "Backquote",
        Code::Minus => "Minus",
        Code::Equal => "Equal",
        Code::BracketLeft => "BracketLeft",
        Code::BracketRight => "BracketRight",
        Code::Backslash => "Backslash",
        Code::Semicolon => "Semicolon",
        Code::Quote => "Quote",
        Code::Comma => "Comma",
        Code::Period => "Period",
        Code::Slash => "Slash",
        Code::Pause => "Pause",
        Code::ScrollLock => "ScrollLock",
        Code::PrintScreen => "PrintScreen",
        Code::NumpadAdd => "NumpadAdd",
        Code::NumpadSubtract => "NumpadSubtract",
        Code::NumpadMultiply => "NumpadMultiply",
        Code::NumpadDivide => "NumpadDivide",
        Code::NumpadDecimal => "NumpadDecimal",
        Code::NumpadEnter => "NumpadEnter",
        _ => unreachable!(),
    }
}
