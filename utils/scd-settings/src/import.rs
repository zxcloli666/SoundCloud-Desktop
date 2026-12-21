use std::path::Path;

use sc_settings::legacy::load_v27;
use sc_settings::to_map;
use serde_json::Value;

use crate::layouts::{LayoutEntry, Zone};
use crate::normalize::normalize;
use crate::pins::{PinnedArtist, PinnedPlaylist};
use crate::types::DesktopSettings;

pub(crate) fn import_legacy(path: &Path) -> Option<(DesktopSettings, Option<String>)> {
    let v27 = load_v27(path)?;
    let key = v27
        .as_object()
        .and_then(|obj| obj.get("wallhavenApiKey"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_owned);
    Some((from_v27(&v27), key))
}

fn snake_to_camel(key: &str) -> String {
    let mut out = String::with_capacity(key.len());
    let mut upper = false;
    for ch in key.chars() {
        if ch == '_' {
            upper = true;
        } else if upper {
            out.push(ch.to_ascii_uppercase());
            upper = false;
        } else {
            out.push(ch);
        }
    }
    out
}

pub(crate) fn from_v27(v27: &Value) -> DesktopSettings {
    let Some(obj) = v27.as_object() else {
        return DesktopSettings::default();
    };
    let mut merged = to_map(&DesktopSettings::default());
    let keys: Vec<String> = merged.keys().cloned().collect();
    for key in keys {
        let Some(raw) = obj.get(&key).or_else(|| obj.get(&snake_to_camel(&key))) else {
            continue;
        };
        let candidate = prepare(&key, raw);
        let prev = merged.insert(key.clone(), candidate);
        if serde_json::from_value::<DesktopSettings>(Value::Object(merged.clone())).is_err()
            && let Some(prev) = prev
        {
            tracing::warn!(%key, "legacy desktop setting rejected");
            merged.insert(key, prev);
        }
    }
    let mut out: DesktopSettings =
        serde_json::from_value(Value::Object(merged)).unwrap_or_default();
    normalize(&mut out);
    out
}

fn prepare(key: &str, raw: &Value) -> Value {
    match key {
        "pinned_playlists" => keep_valid::<PinnedPlaylist>(raw),
        "pinned_artists" => keep_valid::<PinnedArtist>(raw),
        "layouts" => layouts(raw),
        "wallpaper_rotation_names" => keep_strings(raw),
        _ => raw.clone(),
    }
}

fn keep_valid<T: serde::de::DeserializeOwned>(raw: &Value) -> Value {
    match raw.as_array() {
        Some(items) => items
            .iter()
            .filter(|item| serde_json::from_value::<T>((*item).clone()).is_ok())
            .cloned()
            .collect(),
        None => raw.clone(),
    }
}

fn keep_strings(raw: &Value) -> Value {
    match raw.as_array() {
        Some(items) => items
            .iter()
            .filter(|item| item.is_string())
            .cloned()
            .collect(),
        None => raw.clone(),
    }
}

fn layouts(raw: &Value) -> Value {
    match raw.as_object() {
        Some(scopes) => scopes
            .iter()
            .map(|(scope, entries)| {
                (
                    scope.clone(),
                    keep_valid::<LayoutEntry>(&drop_bad_zones(entries)),
                )
            })
            .collect(),
        None => raw.clone(),
    }
}

fn drop_bad_zones(entries: &Value) -> Value {
    let Some(items) = entries.as_array() else {
        return entries.clone();
    };
    items
        .iter()
        .map(|item| {
            let mut item = item.clone();
            if let Some(obj) = item.as_object_mut()
                && let Some(zone) = obj.get("zone")
                && serde_json::from_value::<Zone>(zone.clone()).is_err()
            {
                obj.remove("zone");
            }
            item
        })
        .collect()
}
