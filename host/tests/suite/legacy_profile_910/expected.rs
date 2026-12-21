use serde_json::{Value, json};

pub fn core() -> Vec<(&'static str, Value)> {
    vec![
        ("language", json!("ru")),
        ("app_icon", json!("mono")),
        ("normalize_volume", json!(false)),
        ("skip_silence", json!(true)),
        ("crossfade_sec", json!(7)),
        ("crossfade_curve", json!("linear")),
        ("autoplay", json!(false)),
        ("skip_stuck_after_sec", json!(30)),
        ("search_playback", json!("similar")),
        ("hover_preview_during_playback", json!(true)),
        ("lyrics_highlight", json!("line")),
        ("lyrics_visualizer", json!(true)),
        ("show_error_toasts", json!(false)),
        ("send_error_reports", json!(false)),
        ("blocked_keywords", json!(["nightcore", "slowed"])),
        ("audio_cache_limit_mb", json!(-1)),
    ]
}

pub fn desktop() -> Vec<(&'static str, Value)> {
    vec![
        ("startup_page", json!("search")),
        ("close_action", json!("quit")),
        ("global_hotkeys_enabled", json!(true)),
        ("scheme", json!("white")),
        ("theme_preset", json!("forest")),
        ("accent_color", json!("#22c55e")),
        ("bg_primary", json!("#050e08")),
        ("interface_font", json!("manrope")),
        ("cover_tint", json!(true)),
        ("cover_accent", json!(true)),
        ("mini_player_solid", json!(true)),
        ("perf_mode", json!("light")),
        ("perf_mode_user_set", json!(true)),
        ("ui_scale", json!(120)),
        ("sidebar_collapsed", json!(true)),
        ("custom_css_enabled", json!(false)),
        (
            "custom_css",
            json!(":root { --color-accent: #8b5cf6 !important; }"),
        ),
        ("discord_rpc_enabled", json!(false)),
    ]
}
