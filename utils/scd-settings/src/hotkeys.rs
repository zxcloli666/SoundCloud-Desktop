use std::collections::HashSet;

pub use scd_hotkeys::{GlobalHotkeys, HotkeyAction};

pub fn set_binding(
    hotkeys: &mut GlobalHotkeys,
    action: HotkeyAction,
    raw: &str,
) -> Result<(), String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        hotkeys.slot(action).clear();
        return Ok(());
    }
    let canonical = scd_hotkeys::validate_accelerator(trimmed).map_err(|err| err.to_string())?;
    for other in HotkeyAction::ALL {
        if other != action && hotkeys.get(other) == canonical {
            return Err(format!("shortcut already assigned to {}", other.as_str()));
        }
    }
    *hotkeys.slot(action) = canonical;
    Ok(())
}

pub fn validate_map(hotkeys: &mut GlobalHotkeys) -> Result<(), String> {
    let mut seen: Vec<(HotkeyAction, String)> = Vec::new();
    for action in HotkeyAction::ALL {
        let trimmed = hotkeys.get(action).trim().to_owned();
        if trimmed.is_empty() {
            hotkeys.slot(action).clear();
            continue;
        }
        let canonical =
            scd_hotkeys::validate_accelerator(&trimmed).map_err(|err| err.to_string())?;
        if let Some((owner, _)) = seen.iter().find(|(_, existing)| existing == &canonical) {
            return Err(format!("shortcut already assigned to {}", owner.as_str()));
        }
        seen.push((action, canonical.clone()));
        *hotkeys.slot(action) = canonical;
    }
    Ok(())
}

pub fn clean_map(hotkeys: &mut GlobalHotkeys) {
    let mut seen = HashSet::new();
    for action in HotkeyAction::ALL {
        let trimmed = hotkeys.get(action).trim().to_owned();
        if trimmed.is_empty() {
            hotkeys.slot(action).clear();
            continue;
        }
        match scd_hotkeys::validate_accelerator(&trimmed) {
            Ok(canonical) if seen.insert(canonical.clone()) => {
                *hotkeys.slot(action) = canonical;
            }
            _ => {
                hotkeys.slot(action).clear();
            }
        }
    }
}
