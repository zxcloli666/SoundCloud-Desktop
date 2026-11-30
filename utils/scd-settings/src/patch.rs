use sc_settings::{merge_patch, reset_keys};
use serde::Deserialize;
use serde_json::{Map, Value};
use ts_rs::TS;

use crate::hotkeys;
use crate::normalize::{OBS_PORT_MIN, normalize, port_is_valid};
use crate::types::DesktopSettings;

#[derive(Debug, Default, Clone, Deserialize, TS)]
#[serde(transparent)]
#[ts(type = "Partial<DesktopSettings>")]
pub(crate) struct DesktopPatch(pub Map<String, Value>);

#[derive(Debug, Default, Clone, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub(crate) struct DesktopResetArgs {
    #[serde(default)]
    #[ts(optional, type = "Array<keyof DesktopSettings>")]
    pub keys: Option<Vec<String>>,
}

pub(crate) fn apply_patch(
    settings: &mut DesktopSettings,
    patch: Map<String, Value>,
) -> Result<(), String> {
    let mut next = merge_patch(settings, &patch)?;
    if patch.contains_key("obsPort") && !port_is_valid(next.obs_port) {
        return Err(format!("obsPort must be {OBS_PORT_MIN}..65535"));
    }
    if patch.contains_key("globalHotkeys") {
        hotkeys::validate_map(&mut next.global_hotkeys)?;
    }
    normalize(&mut next);
    *settings = next;
    Ok(())
}

pub(crate) fn apply_reset(
    settings: &mut DesktopSettings,
    keys: Option<&[String]>,
) -> Result<(), String> {
    let Some(keys) = keys else {
        *settings = DesktopSettings::default();
        return Ok(());
    };
    let mut next = reset_keys(settings, keys)?;
    normalize(&mut next);
    *settings = next;
    Ok(())
}
