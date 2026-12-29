use serde_json::{Map, Value, json};

use super::settings::{SettingValue, shown_value};
use crate::exec::port::{Port, invoke};

fn str_field(slice: &Option<Value>, field: &str, fallback: &str) -> String {
    slice
        .as_ref()
        .and_then(|v| v.get(field))
        .and_then(Value::as_str)
        .unwrap_or(fallback)
        .to_owned()
}

fn bool_field(slice: &Option<Value>, field: &str, fallback: bool) -> bool {
    slice
        .as_ref()
        .and_then(|v| v.get(field))
        .and_then(Value::as_bool)
        .unwrap_or(fallback)
}

fn num_field(slice: &Option<Value>, field: &str, fallback: f64) -> f64 {
    slice
        .as_ref()
        .and_then(|v| v.get(field))
        .and_then(Value::as_f64)
        .unwrap_or(fallback)
}

pub fn read_settings(port: &dyn Port) -> Map<String, Value> {
    let core = port.slice("settings.core");
    let desktop = port.slice("settings.desktop");
    let eq = port.slice("sound.eq");
    let voice = port.slice("voice.config");
    let speak = voice.as_ref().and_then(|v| v.get("speak")).cloned();

    let eq_enabled = eq
        .as_ref()
        .and_then(|v| v.get("enabled"))
        .and_then(Value::as_bool)
        .unwrap_or_else(|| bool_field(&core, "eq_enabled", false));
    let eq_preset = eq
        .as_ref()
        .and_then(|v| v.get("preset"))
        .and_then(Value::as_str)
        .map(str::to_owned)
        .unwrap_or_else(|| str_field(&core, "eq_preset", "flat"));

    let entries = [
        (
            "keep_webview",
            SettingValue::Switch(bool_field(&desktop, "keep_webview", false)),
        ),
        (
            "disable_mini_player",
            SettingValue::Switch(bool_field(&desktop, "disable_mini_player", false)),
        ),
        (
            "theme",
            SettingValue::Choice(str_field(&desktop, "scheme", "dark")),
        ),
        (
            "performance",
            SettingValue::Choice(str_field(&desktop, "perf_mode", "beauty")),
        ),
        ("equalizer", SettingValue::Switch(eq_enabled)),
        ("equalizer_preset", SettingValue::Choice(eq_preset)),
        (
            "normalize_volume",
            SettingValue::Switch(bool_field(&core, "normalize_volume", true)),
        ),
        (
            "skip_silence",
            SettingValue::Switch(bool_field(&core, "skip_silence", false)),
        ),
        (
            "crossfade",
            SettingValue::Number(num_field(&core, "crossfade_sec", 0.0)),
        ),
        (
            "crossfade_curve",
            SettingValue::Choice(str_field(&core, "crossfade_curve", "equal_power")),
        ),
        (
            "stream_quality",
            SettingValue::Choice(str_field(&core, "stream_quality", "auto")),
        ),
        (
            "autoplay",
            SettingValue::Switch(bool_field(&core, "autoplay", true)),
        ),
        (
            "wave_hide_liked",
            SettingValue::Switch(bool_field(&core, "soundwave_hide_liked", false)),
        ),
        (
            "wave_hide_listened",
            SettingValue::Switch(bool_field(&core, "soundwave_hide_listened", true)),
        ),
        (
            "lyrics_highlight",
            SettingValue::Choice(str_field(&core, "lyrics_highlight", "word")),
        ),
        (
            "lyrics_visualizer",
            SettingValue::Switch(bool_field(&core, "lyrics_visualizer", false)),
        ),
        (
            "lyrics_auto_sync",
            SettingValue::Switch(bool_field(&desktop, "lyrics_local_autosync", true)),
        ),
        (
            "video_app_background",
            SettingValue::Switch(bool_field(&core, "video_app_background", true)),
        ),
        (
            "home_cover_opacity",
            SettingValue::Number((num_field(&desktop, "deck_cover_opacity", 1.0) * 100.0).round()),
        ),
        (
            "floating_comments",
            SettingValue::Switch(bool_field(&core, "floating_comments", true)),
        ),
        (
            "spoken_replies",
            SettingValue::Switch(bool_field(&speak, "replies", true)),
        ),
        (
            "voice_speed",
            SettingValue::Number(num_field(&speak, "speed", 1.0)),
        ),
        (
            "voice_mode",
            SettingValue::Choice(str_field(&voice, "mode", "pc")),
        ),
    ];
    let mut out = Map::new();
    for (key, value) in entries {
        out.insert(key.to_owned(), shown_value(&value));
    }
    out
}

pub fn apply_setting(port: &dyn Port, key: &str, value: &SettingValue) -> Result<(), String> {
    let (method, args) = match (key, value) {
        ("keep_webview" | "disable_mini_player", SettingValue::Switch(v)) => {
            ("settings.desktop_patch", json!({ (key): v }))
        }
        ("theme", SettingValue::Choice(v)) => ("settings.desktop_patch", json!({ "scheme": v })),
        ("performance", SettingValue::Choice(v)) => {
            ("settings.desktop_set_perf_mode", json!({ "mode": v }))
        }
        ("equalizer", SettingValue::Switch(v)) => ("sound.set_eq_enabled", json!({ "on": v })),
        ("equalizer_preset", SettingValue::Choice(v)) => {
            ("sound.apply_eq_preset", json!({ "id": v }))
        }
        ("normalize_volume", SettingValue::Switch(v)) => {
            ("settings.patch", json!({ "normalize_volume": v }))
        }
        ("skip_silence", SettingValue::Switch(v)) => {
            ("settings.patch", json!({ "skip_silence": v }))
        }
        ("crossfade", SettingValue::Number(v)) => (
            "settings.patch",
            json!({ "crossfade_sec": v.round() as u8 }),
        ),
        ("crossfade_curve", SettingValue::Choice(v)) => {
            ("settings.patch", json!({ "crossfade_curve": v }))
        }
        ("stream_quality", SettingValue::Choice(v)) => {
            ("settings.patch", json!({ "stream_quality": v }))
        }
        ("autoplay", SettingValue::Switch(v)) => ("settings.patch", json!({ "autoplay": v })),
        ("wave_hide_liked", SettingValue::Switch(v)) => {
            ("settings.patch", json!({ "soundwave_hide_liked": v }))
        }
        ("wave_hide_listened", SettingValue::Switch(v)) => {
            ("settings.patch", json!({ "soundwave_hide_listened": v }))
        }
        ("lyrics_highlight", SettingValue::Choice(v)) => {
            ("settings.patch", json!({ "lyrics_highlight": v }))
        }
        ("lyrics_visualizer", SettingValue::Switch(v)) => {
            ("settings.patch", json!({ "lyrics_visualizer": v }))
        }
        ("lyrics_auto_sync", SettingValue::Switch(v)) => (
            "settings.desktop_patch",
            json!({ "lyrics_local_autosync": v }),
        ),
        ("video_app_background", SettingValue::Switch(v)) => {
            ("settings.patch", json!({ "video_app_background": v }))
        }
        ("home_cover_opacity", SettingValue::Number(v)) => (
            "settings.desktop_patch",
            json!({ "deck_cover_opacity": v / 100.0 }),
        ),
        ("floating_comments", SettingValue::Switch(v)) => {
            ("settings.patch", json!({ "floating_comments": v }))
        }
        ("spoken_replies", SettingValue::Switch(v)) => {
            ("voice.patch", json!({ "speak": { "replies": v } }))
        }
        ("voice_speed", SettingValue::Number(v)) => {
            ("voice.patch", json!({ "speak": { "speed": v } }))
        }
        ("voice_mode", SettingValue::Choice(v)) => ("voice.patch", json!({ "mode": v })),
        _ => return Err("bad_setting".to_owned()),
    };
    invoke(port, method, args).map(drop)
}
