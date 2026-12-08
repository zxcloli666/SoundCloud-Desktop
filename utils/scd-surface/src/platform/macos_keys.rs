use objc2_app_kit::{NSEvent, NSEventModifierFlags};

use crate::types::{KeyCode, Modifiers, SurfaceInput};

pub(crate) fn translate_key_event(event: &NSEvent, down: bool) -> SurfaceInput {
    let modifiers = extract_modifiers(event.modifierFlags());
    let key = map_keycode(event.keyCode(), event);
    if down {
        let text = event
            .charactersIgnoringModifiers()
            .map(|s| s.to_string())
            .filter(|s| !s.is_empty());
        SurfaceInput::KeyDown {
            key,
            text,
            modifiers,
        }
    } else {
        SurfaceInput::KeyUp { key, modifiers }
    }
}

fn extract_modifiers(flags: NSEventModifierFlags) -> Modifiers {
    Modifiers {
        shift: flags.contains(NSEventModifierFlags::Shift),
        ctrl: flags.contains(NSEventModifierFlags::Control),
        alt: flags.contains(NSEventModifierFlags::Option),
        meta: flags.contains(NSEventModifierFlags::Command),
    }
}

fn map_keycode(code: u16, event: &NSEvent) -> KeyCode {
    match code {
        53 => KeyCode::Escape,
        36 | 76 => KeyCode::Enter,
        49 => KeyCode::Space,
        48 => KeyCode::Tab,
        51 => KeyCode::Backspace,
        126 => KeyCode::ArrowUp,
        125 => KeyCode::ArrowDown,
        123 => KeyCode::ArrowLeft,
        124 => KeyCode::ArrowRight,
        _ => event
            .charactersIgnoringModifiers()
            .map(|s| s.to_string())
            .and_then(|s| {
                let mut chars = s.chars();
                let ch = chars.next()?;
                chars.next().is_none().then(|| ch.to_ascii_lowercase())
            })
            .map_or(KeyCode::Unknown, KeyCode::Char),
    }
}
