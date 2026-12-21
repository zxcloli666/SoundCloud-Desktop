use sc_settings::{merge_patch, reset_keys};
use serde::Deserialize;
use serde_json::{Map, Value};
use ts_rs::TS;

use crate::hotkeys;
use crate::normalize::{OBS_PORT_MIN, normalize, port_is_valid};
use crate::types::DesktopSettings;

const WALLHAVEN_KEY_FIELD: &str = "wallhaven_api_key";
const WALLHAVEN_SET_FIELD: &str = "wallhaven_api_key_set";

#[derive(Debug, Default, Clone, Deserialize, TS)]
#[serde(transparent)]
#[ts(
    type = "Partial<Omit<DesktopSettings, \"wallhaven_api_key_set\">> & { wallhaven_api_key?: string }"
)]
pub(crate) struct DesktopPatch(pub Map<String, Value>);

#[derive(Debug, Default, Clone, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub(crate) struct DesktopResetArgs {
    #[serde(default)]
    #[ts(
        optional,
        type = "Array<Exclude<keyof DesktopSettings, \"wallhaven_api_key_set\"> | \"wallhaven_api_key\">"
    )]
    pub keys: Option<Vec<String>>,
}

pub(crate) fn split_wallhaven_patch(
    patch: &mut Map<String, Value>,
) -> Result<Option<String>, String> {
    if patch.contains_key(WALLHAVEN_SET_FIELD) {
        return Err("wallhaven_api_key_set is read-only; set wallhaven_api_key instead".to_owned());
    }
    let Some(raw) = patch.remove(WALLHAVEN_KEY_FIELD) else {
        return Ok(None);
    };
    let text = raw
        .as_str()
        .ok_or_else(|| "wallhaven_api_key must be a string".to_owned())?;
    Ok(Some(text.to_owned()))
}

pub(crate) fn split_wallhaven_reset(keys: Option<&[String]>) -> (bool, Option<Vec<String>>) {
    let Some(keys) = keys else {
        return (true, None);
    };
    let mut reset_secret = false;
    let mut rest = Vec::with_capacity(keys.len());
    for key in keys {
        if key == WALLHAVEN_KEY_FIELD || key == WALLHAVEN_SET_FIELD {
            reset_secret = true;
        } else {
            rest.push(key.clone());
        }
    }
    (reset_secret, Some(rest))
}

pub(crate) fn apply_patch(
    settings: &mut DesktopSettings,
    patch: Map<String, Value>,
) -> Result<(), String> {
    if patch.is_empty() {
        return Ok(());
    }
    let mut next = merge_patch(settings, &patch)?;
    if patch.contains_key("obs_port") && !port_is_valid(next.obs_port) {
        return Err(format!("obs_port must be {OBS_PORT_MIN}..65535"));
    }
    if patch.contains_key("global_hotkeys") {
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
    if keys.is_empty() {
        return Ok(());
    }
    let mut next = reset_keys(settings, keys)?;
    normalize(&mut next);
    *settings = next;
    Ok(())
}
