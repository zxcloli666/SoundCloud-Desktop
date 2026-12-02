use sc_rpc::RpcError;
use scd_hotkeys::{HotkeyAction, validate_accelerator};
use scd_settings::DesktopSettings;

pub const INVALID: &str = "hotkey_invalid";
pub const DUPLICATE: &str = "hotkey_duplicate";

pub fn check(raw: &str, desktop: &DesktopSettings) -> Result<Option<String>, RpcError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    let canonical = validate_accelerator(trimmed).map_err(|problem| {
        let name = serde_json::to_value(problem)
            .ok()
            .and_then(|value| value.as_str().map(str::to_owned))
            .unwrap_or_default();
        RpcError::new(INVALID, name)
    })?;
    if desktop.global_hotkeys_enabled
        && let Some(owner) = HotkeyAction::ALL
            .into_iter()
            .find(|action| desktop.global_hotkeys.get(*action) == canonical)
    {
        return Err(RpcError::new(DUPLICATE, owner.as_str()));
    }
    Ok(Some(canonical))
}
