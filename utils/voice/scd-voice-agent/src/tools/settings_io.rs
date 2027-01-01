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
            "tray_left_click",
            SettingValue::Choice(str_field(&desktop, "tray_left_click", "mini_player")),
        ),
        (
            "disable_local_hotkeys",
            SettingValue::Switch(bool_field(&desktop, "disable_local_hotkeys", false)),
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
            "volume_boost_200",
            SettingValue::Switch(bool_field(&desktop, "volume_boost_200", false)),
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
            "wave_no_remixes",
            SettingValue::Switch(bool_field(&core, "soundwave_no_remixes", false)),
        ),
        (
            "wave_discovery",
            SettingValue::Number((num_field(&core, "soundwave_discovery", 0.5) * 100.0).round()),
        ),
        (
            "wave_popularity",
            SettingValue::Number((num_field(&core, "soundwave_popularity", 0.5) * 100.0).round()),
        ),
        (
            "wave_energy",
            SettingValue::Number((num_field(&core, "soundwave_energy", 0.5) * 100.0).round()),
        ),
        (
            "wave_mood",
            SettingValue::Number((num_field(&core, "soundwave_mood", 0.5) * 100.0).round()),
        ),
        (
            "wave_focus",
            SettingValue::Number((num_field(&core, "soundwave_focus", 0.5) * 100.0).round()),
        ),
        (
            "wave_versions",
            SettingValue::Choice(str_field(&core, "soundwave_versions", "all")),
        ),
        (
            "wave_anchor",
            SettingValue::Choice(str_field(&core, "soundwave_anchor", "library")),
        ),
        (
            "wave_preset",
            SettingValue::Choice(str_field(&core, "soundwave_active_preset", "default")),
        ),
        (
            "wave_era",
            SettingValue::Choice(str_field(&core, "soundwave_era", "all")),
        ),
        (
            "wave_duration",
            SettingValue::Choice(str_field(&core, "soundwave_duration", "all")),
        ),
        (
            "wave_vocals",
            SettingValue::Choice(str_field(&core, "soundwave_vocals", "all")),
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
            "lyrics_visualizer_style",
            SettingValue::Choice(str_field(&desktop, "lyrics_visualizer_style", "bars")),
        ),
        (
            "lyrics_auto_sync",
            SettingValue::Switch(bool_field(&desktop, "lyrics_local_autosync", true)),
        ),
        (
            "mini_player_karaoke",
            SettingValue::Switch(bool_field(&desktop, "mini_player_karaoke", false)),
        ),
        (
            "hide_click_through_border",
            SettingValue::Switch(bool_field(&desktop, "hide_click_through_border", false)),
        ),
        (
            "show_stars_background",
            SettingValue::Switch(bool_field(&desktop, "show_stars_background", true)),
        ),
        (
            "hide_flowdeck_sides",
            SettingValue::Switch(bool_field(&desktop, "hide_flowdeck_sides", false)),
        ),
        (
            "queue_panel_pinned",
            SettingValue::Switch(bool_field(&desktop, "queue_panel_pinned", false)),
        ),
        (
            "search_tiles_always_show_labels",
            SettingValue::Switch(bool_field(
                &desktop,
                "search_tiles_always_show_labels",
                true,
            )),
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
        ("keep_webview", SettingValue::Switch(v)) => {
            ("settings.desktop_patch", json!({ "keep_webview": v }))
        }
        ("tray_left_click", SettingValue::Choice(v)) => {
            ("settings.desktop_patch", json!({ "tray_left_click": v }))
        }
        ("disable_local_hotkeys", SettingValue::Switch(v)) => (
            "settings.desktop_patch",
            json!({ "disable_local_hotkeys": v }),
        ),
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
        ("volume_boost_200", SettingValue::Switch(v)) => {
            ("settings.desktop_patch", json!({ "volume_boost_200": v }))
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
        ("wave_no_remixes", SettingValue::Switch(v)) => {
            ("settings.patch", json!({ "soundwave_no_remixes": v }))
        }
        ("wave_discovery", SettingValue::Number(v)) => (
            "settings.patch",
            json!({ "soundwave_discovery": v / 100.0, "soundwave_active_preset": Value::Null }),
        ),
        ("wave_popularity", SettingValue::Number(v)) => (
            "settings.patch",
            json!({ "soundwave_popularity": v / 100.0, "soundwave_active_preset": Value::Null }),
        ),
        ("wave_energy", SettingValue::Number(v)) => (
            "settings.patch",
            json!({ "soundwave_energy": v / 100.0, "soundwave_active_preset": Value::Null }),
        ),
        ("wave_mood", SettingValue::Number(v)) => (
            "settings.patch",
            json!({ "soundwave_mood": v / 100.0, "soundwave_active_preset": Value::Null }),
        ),
        ("wave_focus", SettingValue::Number(v)) => (
            "settings.patch",
            json!({ "soundwave_focus": v / 100.0, "soundwave_active_preset": Value::Null }),
        ),
        ("wave_versions", SettingValue::Choice(v)) => (
            "settings.patch",
            json!({
                "soundwave_versions": v,
                "soundwave_no_remixes": v != "all",
                "soundwave_active_preset": Value::Null
            }),
        ),
        ("wave_anchor", SettingValue::Choice(v)) => (
            "settings.patch",
            json!({ "soundwave_anchor": v, "soundwave_active_preset": Value::Null }),
        ),
        ("wave_preset", SettingValue::Choice(v)) => ("settings.patch", wave_preset_patch(v)),
        ("wave_era", SettingValue::Choice(v)) => (
            "settings.patch",
            json!({ "soundwave_era": v, "soundwave_active_preset": Value::Null }),
        ),
        ("wave_duration", SettingValue::Choice(v)) => (
            "settings.patch",
            json!({ "soundwave_duration": v, "soundwave_active_preset": Value::Null }),
        ),
        ("wave_vocals", SettingValue::Choice(v)) => (
            "settings.patch",
            json!({ "soundwave_vocals": v, "soundwave_active_preset": Value::Null }),
        ),
        ("lyrics_highlight", SettingValue::Choice(v)) => {
            ("settings.patch", json!({ "lyrics_highlight": v }))
        }
        ("lyrics_visualizer", SettingValue::Switch(v)) => {
            ("settings.patch", json!({ "lyrics_visualizer": v }))
        }
        ("lyrics_visualizer_style", SettingValue::Choice(v)) => (
            "settings.desktop_patch",
            json!({ "lyrics_visualizer_style": v }),
        ),
        ("lyrics_auto_sync", SettingValue::Switch(v)) => (
            "settings.desktop_patch",
            json!({ "lyrics_local_autosync": v }),
        ),
        ("mini_player_karaoke", SettingValue::Switch(v)) => (
            "settings.desktop_patch",
            json!({ "mini_player_karaoke": v }),
        ),
        ("hide_click_through_border", SettingValue::Switch(v)) => (
            "settings.desktop_patch",
            json!({ "hide_click_through_border": v }),
        ),
        ("show_stars_background", SettingValue::Switch(v)) => (
            "settings.desktop_patch",
            json!({ "show_stars_background": v }),
        ),
        ("hide_flowdeck_sides", SettingValue::Switch(v)) => (
            "settings.desktop_patch",
            json!({ "hide_flowdeck_sides": v }),
        ),
        ("queue_panel_pinned", SettingValue::Switch(v)) => {
            ("settings.desktop_patch", json!({ "queue_panel_pinned": v }))
        }
        ("search_tiles_always_show_labels", SettingValue::Switch(v)) => (
            "settings.desktop_patch",
            json!({ "search_tiles_always_show_labels": v }),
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

fn wave_preset_patch(preset: &str) -> Value {
    match preset {
        "discover" => json!({
            "soundwave_discovery": 0.85,
            "soundwave_popularity": 0.45,
            "soundwave_versions": "all",
            "soundwave_no_remixes": false,
            "soundwave_active_preset": "discover"
        }),
        "hits" => json!({
            "soundwave_discovery": 0.35,
            "soundwave_popularity": 0.85,
            "soundwave_versions": "all",
            "soundwave_no_remixes": false,
            "soundwave_active_preset": "hits"
        }),
        "underground" => json!({
            "soundwave_discovery": 0.75,
            "soundwave_popularity": 0.15,
            "soundwave_versions": "originals",
            "soundwave_no_remixes": true,
            "soundwave_active_preset": "underground"
        }),
        _ => json!({
            "soundwave_discovery": 0.5,
            "soundwave_popularity": 0.5,
            "soundwave_versions": "all",
            "soundwave_no_remixes": false,
            "soundwave_anchor": "library",
            "soundwave_active_preset": Value::Null
        }),
    }
}
