use crate::common;

use common::app_rig::AppRig;
use scd_voice_agent::tools::settings::{SETTING_KEYS, SettingValue, parse_setting};
use serde_json::json;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn get_settings_reads_all_keys_from_real_slices() {
    let rig = AppRig::start(None);
    let read = rig.run("get_settings", json!({}));
    assert_eq!(read.result["ok"], true);
    assert!(read.returns);
    let settings = read.result["settings"].as_object().unwrap();
    assert_eq!(settings.len(), SETTING_KEYS.len());
    assert_eq!(settings["keep_webview"], "off");
    for key in SETTING_KEYS {
        assert!(settings.contains_key(key), "missing {key}");
    }
    assert!(!settings.contains_key("wave_mode"));
    assert_eq!(settings["theme"], "dark");
    assert_eq!(settings["performance"], "beauty");
    assert_eq!(settings["equalizer"], "off");
    assert_eq!(settings["equalizer_preset"], "flat");
    assert_eq!(settings["normalize_volume"], "on");
    assert_eq!(settings["skip_silence"], "off");
    assert_eq!(settings["crossfade"], 0);
    assert_eq!(settings["crossfade_curve"], "equal_power");
    assert_eq!(settings["stream_quality"], "auto");
    assert_eq!(settings["autoplay"], "on");
    assert_eq!(settings["wave_hide_liked"], "off");
    assert_eq!(settings["wave_hide_listened"], "on");
    assert_eq!(settings["wave_discovery"], 50);
    assert_eq!(settings["wave_popularity"], 50);
    assert_eq!(settings["wave_energy"], 50);
    assert_eq!(settings["wave_mood"], 50);
    assert_eq!(settings["wave_focus"], 50);
    assert_eq!(settings["wave_versions"], "all");
    assert_eq!(settings["wave_anchor"], "library");
    assert_eq!(settings["wave_preset"], "default");
    assert_eq!(settings["wave_era"], "all");
    assert_eq!(settings["wave_duration"], "all");
    assert_eq!(settings["wave_vocals"], "all");
    assert_eq!(settings["lyrics_highlight"], "word");
    assert_eq!(settings["lyrics_visualizer"], "off");
    assert_eq!(settings["lyrics_auto_sync"], "on");
    assert_eq!(settings["video_app_background"], "on");
    assert_eq!(settings["home_cover_opacity"], 100);
    assert_eq!(settings["floating_comments"], "on");
    assert_eq!(settings["spoken_replies"], "on");
    assert_eq!(settings["voice_speed"], 1);
    assert_eq!(settings["voice_mode"], "pc");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn set_setting_dispatches_exact_rpc_and_args_for_all_rules() {
    let rig = AppRig::start(None);
    let cases = [
        (
            "keep_webview",
            "on",
            json!("on"),
            "settings.desktop_patch",
            json!({ "keep_webview": true }),
        ),
        (
            "theme",
            "White",
            json!("white"),
            "settings.desktop_patch",
            json!({ "scheme": "white" }),
        ),
        (
            "performance",
            "light",
            json!("light"),
            "settings.desktop_set_perf_mode",
            json!({ "mode": "light" }),
        ),
        (
            "equalizer",
            "on",
            json!("on"),
            "sound.set_eq_enabled",
            json!({ "on": true }),
        ),
        (
            "equalizer_preset",
            "bassboost",
            json!("bassBoost"),
            "sound.apply_eq_preset",
            json!({ "id": "bassBoost" }),
        ),
        (
            "normalize_volume",
            "off",
            json!("off"),
            "settings.patch",
            json!({ "normalize_volume": false }),
        ),
        (
            "skip_silence",
            "yes",
            json!("on"),
            "settings.patch",
            json!({ "skip_silence": true }),
        ),
        (
            "crossfade",
            "30",
            json!(12),
            "settings.patch",
            json!({ "crossfade_sec": 12 }),
        ),
        (
            "crossfade_curve",
            "Smooth",
            json!("smooth"),
            "settings.patch",
            json!({ "crossfade_curve": "smooth" }),
        ),
        (
            "stream_quality",
            "uq",
            json!("uq"),
            "settings.patch",
            json!({ "stream_quality": "uq" }),
        ),
        (
            "autoplay",
            "0",
            json!("off"),
            "settings.patch",
            json!({ "autoplay": false }),
        ),
        (
            "wave_hide_liked",
            "1",
            json!("on"),
            "settings.patch",
            json!({ "soundwave_hide_liked": true }),
        ),
        (
            "wave_hide_listened",
            "false",
            json!("off"),
            "settings.patch",
            json!({ "soundwave_hide_listened": false }),
        ),
        (
            "lyrics_highlight",
            "line",
            json!("line"),
            "settings.patch",
            json!({ "lyrics_highlight": "line" }),
        ),
        (
            "lyrics_visualizer",
            "true",
            json!("on"),
            "settings.patch",
            json!({ "lyrics_visualizer": true }),
        ),
        (
            "lyrics_auto_sync",
            "off",
            json!("off"),
            "settings.desktop_patch",
            json!({ "lyrics_local_autosync": false }),
        ),
        (
            "video_app_background",
            "off",
            json!("off"),
            "settings.patch",
            json!({ "video_app_background": false }),
        ),
        (
            "home_cover_opacity",
            "42",
            json!(40),
            "settings.desktop_patch",
            json!({ "deck_cover_opacity": 0.4 }),
        ),
        (
            "floating_comments",
            "no",
            json!("off"),
            "settings.patch",
            json!({ "floating_comments": false }),
        ),
        (
            "spoken_replies",
            "off",
            json!("off"),
            "voice.patch",
            json!({ "speak": { "replies": false } }),
        ),
        (
            "voice_speed",
            "1,17",
            json!(1.15),
            "voice.patch",
            json!({ "speak": { "speed": 1.15 } }),
        ),
        (
            "voice_mode",
            "Hybrid",
            json!("hybrid"),
            "voice.patch",
            json!({ "mode": "hybrid" }),
        ),
        (
            "tray_left_click",
            "show_window",
            json!("show_window"),
            "settings.desktop_patch",
            json!({ "tray_left_click": "show_window" }),
        ),
        (
            "disable_local_hotkeys",
            "on",
            json!("on"),
            "settings.desktop_patch",
            json!({ "disable_local_hotkeys": true }),
        ),
        (
            "volume_boost_200",
            "on",
            json!("on"),
            "settings.desktop_patch",
            json!({ "volume_boost_200": true }),
        ),
        (
            "wave_no_remixes",
            "on",
            json!("on"),
            "settings.patch",
            json!({ "soundwave_no_remixes": true }),
        ),
        (
            "wave_discovery",
            "82",
            json!(80),
            "settings.patch",
            json!({ "soundwave_discovery": 0.8, "soundwave_active_preset": null }),
        ),
        (
            "wave_popularity",
            "18",
            json!(20),
            "settings.patch",
            json!({ "soundwave_popularity": 0.2, "soundwave_active_preset": null }),
        ),
        (
            "wave_energy",
            "73",
            json!(75),
            "settings.patch",
            json!({ "soundwave_energy": 0.75, "soundwave_active_preset": null }),
        ),
        (
            "wave_mood",
            "22",
            json!(20),
            "settings.patch",
            json!({ "soundwave_mood": 0.2, "soundwave_active_preset": null }),
        ),
        (
            "wave_focus",
            "34",
            json!(35),
            "settings.patch",
            json!({ "soundwave_focus": 0.35, "soundwave_active_preset": null }),
        ),
        (
            "wave_versions",
            "originals",
            json!("originals"),
            "settings.patch",
            json!({ "soundwave_versions": "originals", "soundwave_no_remixes": true, "soundwave_active_preset": null }),
        ),
        (
            "wave_anchor",
            "recent",
            json!("recent"),
            "settings.patch",
            json!({ "soundwave_anchor": "recent", "soundwave_active_preset": null }),
        ),
        (
            "wave_preset",
            "underground",
            json!("underground"),
            "settings.patch",
            json!({
                "soundwave_discovery": 0.75,
                "soundwave_popularity": 0.15,
                "soundwave_versions": "originals",
                "soundwave_no_remixes": true,
                "soundwave_active_preset": "underground"
            }),
        ),
        (
            "wave_era",
            "fresh",
            json!("fresh"),
            "settings.patch",
            json!({ "soundwave_era": "fresh", "soundwave_active_preset": null }),
        ),
        (
            "wave_duration",
            "long",
            json!("long"),
            "settings.patch",
            json!({ "soundwave_duration": "long", "soundwave_active_preset": null }),
        ),
        (
            "wave_vocals",
            "instrumental",
            json!("instrumental"),
            "settings.patch",
            json!({ "soundwave_vocals": "instrumental", "soundwave_active_preset": null }),
        ),
        (
            "lyrics_visualizer_style",
            "trap_nation",
            json!("trap_nation"),
            "settings.desktop_patch",
            json!({ "lyrics_visualizer_style": "trap_nation" }),
        ),
        (
            "mini_player_karaoke",
            "on",
            json!("on"),
            "settings.desktop_patch",
            json!({ "mini_player_karaoke": true }),
        ),
        (
            "hide_click_through_border",
            "on",
            json!("on"),
            "settings.desktop_patch",
            json!({ "hide_click_through_border": true }),
        ),
        (
            "show_stars_background",
            "off",
            json!("off"),
            "settings.desktop_patch",
            json!({ "show_stars_background": false }),
        ),
        (
            "hide_flowdeck_sides",
            "on",
            json!("on"),
            "settings.desktop_patch",
            json!({ "hide_flowdeck_sides": true }),
        ),
        (
            "queue_panel_pinned",
            "on",
            json!("on"),
            "settings.desktop_patch",
            json!({ "queue_panel_pinned": true }),
        ),
        (
            "search_tiles_always_show_labels",
            "off",
            json!("off"),
            "settings.desktop_patch",
            json!({ "search_tiles_always_show_labels": false }),
        ),
    ];

    assert_eq!(cases.len(), SETTING_KEYS.len());
    for (key, raw, shown, expected_method, expected_args) in cases {
        let before = rig.calls().len();
        let ran = rig.run("set_setting", json!({ "key": key, "value": raw }));
        assert_eq!(
            ran.result,
            json!({ "ok": true, "key": key, "value": shown }),
            "{key}"
        );
        let recorded = rig.calls();
        assert_eq!(recorded.len(), before + 1, "{key}");
        assert_eq!(recorded[before].0, expected_method, "{key}");
        assert_eq!(recorded[before].1, expected_args, "{key}");
    }

    let wrong = rig.run("set_setting", json!({ "key": "theme", "value": "blue" }));
    assert_eq!(
        wrong.result,
        json!({ "ok": false, "reason": "bad_value", "allowed": "dark|white|system" })
    );
    assert!(wrong.returns);

    let dropped = rig.run(
        "set_setting",
        json!({ "key": "wave_mode", "value": "similar" }),
    );
    assert_eq!(
        dropped.result,
        json!({ "ok": false, "reason": "bad_args:key" })
    );
    let closed = rig.run("set_setting", json!({ "key": "customCss", "value": "x" }));
    assert_eq!(
        closed.result,
        json!({ "ok": false, "reason": "bad_args:key" })
    );
}

#[test]
fn setting_value_parser_handles_switches_choices_and_ranges() {
    assert_eq!(
        parse_setting("autoplay", "ON"),
        Some(SettingValue::Switch(true))
    );
    assert_eq!(
        parse_setting("autoplay", "off"),
        Some(SettingValue::Switch(false))
    );
    assert_eq!(parse_setting("autoplay", "maybe"), None);
    assert_eq!(
        parse_setting("equalizer_preset", "bassboost"),
        Some(SettingValue::Choice("bassBoost".into()))
    );
    assert_eq!(parse_setting("stream_quality", "ultra"), None);
    assert_eq!(
        parse_setting("voice_speed", "1,17"),
        Some(SettingValue::Number(1.15))
    );
    assert_eq!(
        parse_setting("voice_speed", "9"),
        Some(SettingValue::Number(1.3))
    );
    assert_eq!(
        parse_setting("home_cover_opacity", "42"),
        Some(SettingValue::Number(40.0))
    );
    assert_eq!(parse_setting("crossfade", ""), None);
    assert_eq!(
        parse_setting("crossfade_curve", "Smooth"),
        Some(SettingValue::Choice("smooth".into()))
    );
    assert_eq!(parse_setting("crossfade_curve", "round"), None);
    assert_eq!(
        parse_setting("wave_discovery", "82"),
        Some(SettingValue::Number(80.0))
    );
    assert_eq!(
        parse_setting("wave_popularity", "18"),
        Some(SettingValue::Number(20.0))
    );
    assert_eq!(
        parse_setting("wave_versions", "Originals"),
        Some(SettingValue::Choice("originals".into()))
    );
    assert_eq!(parse_setting("wave_versions", "bootlegs"), None);
    assert_eq!(
        parse_setting("wave_preset", "Hits"),
        Some(SettingValue::Choice("hits".into()))
    );
    assert_eq!(
        parse_setting("wave_energy", "73"),
        Some(SettingValue::Number(75.0))
    );
    assert_eq!(
        parse_setting("wave_mood", "22"),
        Some(SettingValue::Number(20.0))
    );
    assert_eq!(
        parse_setting("wave_focus", "34"),
        Some(SettingValue::Number(35.0))
    );
    assert_eq!(
        parse_setting("wave_era", "Classic"),
        Some(SettingValue::Choice("classic".into()))
    );
    assert_eq!(parse_setting("wave_era", "90s"), None);
    assert_eq!(
        parse_setting("wave_duration", "Short"),
        Some(SettingValue::Choice("short".into()))
    );
    assert_eq!(
        parse_setting("wave_vocals", "Instrumental"),
        Some(SettingValue::Choice("instrumental".into()))
    );
}
