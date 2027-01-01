use sc_settings::EQ_PRESETS;
use serde_json::{Value, json};

pub use super::settings_io::{apply_setting, read_settings};

pub const SETTING_KEYS: [&str; 44] = [
    "keep_webview",
    "tray_left_click",
    "disable_local_hotkeys",
    "theme",
    "performance",
    "equalizer",
    "equalizer_preset",
    "normalize_volume",
    "volume_boost_200",
    "skip_silence",
    "crossfade",
    "crossfade_curve",
    "stream_quality",
    "autoplay",
    "wave_hide_liked",
    "wave_hide_listened",
    "wave_no_remixes",
    "wave_discovery",
    "wave_popularity",
    "wave_energy",
    "wave_mood",
    "wave_focus",
    "wave_versions",
    "wave_anchor",
    "wave_preset",
    "wave_era",
    "wave_duration",
    "wave_vocals",
    "lyrics_highlight",
    "lyrics_visualizer",
    "lyrics_visualizer_style",
    "lyrics_auto_sync",
    "mini_player_karaoke",
    "hide_click_through_border",
    "show_stars_background",
    "hide_flowdeck_sides",
    "queue_panel_pinned",
    "search_tiles_always_show_labels",
    "video_app_background",
    "home_cover_opacity",
    "floating_comments",
    "spoken_replies",
    "voice_speed",
    "voice_mode",
];

const ON: [&str; 4] = ["on", "true", "yes", "1"];
const OFF: [&str; 4] = ["off", "false", "no", "0"];
const THEMES: [&str; 3] = ["dark", "white", "system"];
const PERF_MODES: [&str; 3] = ["light", "medium", "beauty"];
const CROSSFADE_CURVES: [&str; 3] = ["equal_power", "linear", "smooth"];
const STREAM_QUALITIES: [&str; 4] = ["auto", "sq", "hq", "uq"];
const TRAY_LEFT_CLICKS: [&str; 2] = ["mini_player", "show_window"];
const LYRICS_VISUALIZER_STYLES: [&str; 2] = ["bars", "trap_nation"];
const LYRICS_HIGHLIGHTS: [&str; 2] = ["word", "line"];
const VOICE_MODES: [&str; 4] = ["server", "hybrid", "pc", "custom"];
const WAVE_VERSIONS: [&str; 3] = ["all", "no_remixes", "originals"];
const WAVE_ANCHORS: [&str; 3] = ["library", "recent", "custom"];
const WAVE_PRESETS: [&str; 4] = ["default", "discover", "hits", "underground"];
const WAVE_ERAS: [&str; 4] = ["all", "new", "fresh", "classic"];
const WAVE_DURATIONS: [&str; 4] = ["all", "short", "medium", "long"];
const WAVE_VOCALS: [&str; 3] = ["all", "vocal", "instrumental"];

#[derive(Debug, Clone, PartialEq)]
pub enum SettingValue {
    Switch(bool),
    Choice(String),
    Number(f64),
}

enum Rule {
    Switch,
    Choice(Vec<&'static str>),
    Range { min: f64, max: f64, step: f64 },
}

fn eq_preset_ids() -> Vec<&'static str> {
    EQ_PRESETS.iter().map(|preset| preset.id).collect()
}

fn rule_of(key: &str) -> Option<Rule> {
    Some(match key {
        "theme" => Rule::Choice(THEMES.to_vec()),
        "performance" => Rule::Choice(PERF_MODES.to_vec()),
        "tray_left_click" => Rule::Choice(TRAY_LEFT_CLICKS.to_vec()),
        "keep_webview"
        | "disable_local_hotkeys"
        | "equalizer"
        | "volume_boost_200"
        | "wave_no_remixes"
        | "mini_player_karaoke"
        | "hide_click_through_border"
        | "show_stars_background"
        | "hide_flowdeck_sides"
        | "queue_panel_pinned"
        | "search_tiles_always_show_labels" => Rule::Switch,
        "lyrics_visualizer_style" => Rule::Choice(LYRICS_VISUALIZER_STYLES.to_vec()),
        "equalizer_preset" => Rule::Choice(eq_preset_ids()),
        "normalize_volume" => Rule::Switch,
        "skip_silence" => Rule::Switch,
        "crossfade" => Rule::Range {
            min: 0.0,
            max: 12.0,
            step: 1.0,
        },
        "crossfade_curve" => Rule::Choice(CROSSFADE_CURVES.to_vec()),
        "stream_quality" => Rule::Choice(STREAM_QUALITIES.to_vec()),
        "autoplay" => Rule::Switch,
        "wave_hide_liked" => Rule::Switch,
        "wave_hide_listened" => Rule::Switch,
        "wave_discovery" | "wave_popularity" | "wave_energy" | "wave_mood" | "wave_focus" => {
            Rule::Range {
                min: 0.0,
                max: 100.0,
                step: 5.0,
            }
        }
        "wave_versions" => Rule::Choice(WAVE_VERSIONS.to_vec()),
        "wave_anchor" => Rule::Choice(WAVE_ANCHORS.to_vec()),
        "wave_preset" => Rule::Choice(WAVE_PRESETS.to_vec()),
        "wave_era" => Rule::Choice(WAVE_ERAS.to_vec()),
        "wave_duration" => Rule::Choice(WAVE_DURATIONS.to_vec()),
        "wave_vocals" => Rule::Choice(WAVE_VOCALS.to_vec()),
        "lyrics_highlight" => Rule::Choice(LYRICS_HIGHLIGHTS.to_vec()),
        "lyrics_visualizer" => Rule::Switch,
        "lyrics_auto_sync" => Rule::Switch,
        "video_app_background" => Rule::Switch,
        "home_cover_opacity" => Rule::Range {
            min: 0.0,
            max: 100.0,
            step: 5.0,
        },
        "floating_comments" => Rule::Switch,
        "spoken_replies" => Rule::Switch,
        "voice_speed" => Rule::Range {
            min: 0.8,
            max: 1.3,
            step: 0.05,
        },
        "voice_mode" => Rule::Choice(VOICE_MODES.to_vec()),
        _ => return None,
    })
}

fn snap(value: f64, min: f64, max: f64, step: f64) -> f64 {
    let clamped = value.clamp(min, max);
    ((clamped / step).round() * step * 100.0).round() / 100.0
}

pub fn parse_setting(key: &str, raw: &str) -> Option<SettingValue> {
    let rule = rule_of(key)?;
    let text = raw.trim().to_lowercase();
    match rule {
        Rule::Switch => {
            if ON.contains(&text.as_str()) {
                Some(SettingValue::Switch(true))
            } else if OFF.contains(&text.as_str()) {
                Some(SettingValue::Switch(false))
            } else {
                None
            }
        }
        Rule::Choice(options) => options
            .into_iter()
            .find(|option| option.to_lowercase() == text)
            .map(|option| SettingValue::Choice(option.to_owned())),
        Rule::Range { min, max, step } => {
            if text.is_empty() {
                return None;
            }
            let value = text.replace(',', ".").parse::<f64>().ok()?;
            value
                .is_finite()
                .then(|| SettingValue::Number(snap(value, min, max, step)))
        }
    }
}

pub fn allowed_values(key: &str) -> String {
    match rule_of(key) {
        Some(Rule::Switch) => "on|off".to_owned(),
        Some(Rule::Choice(options)) => options.join("|"),
        Some(Rule::Range { min, max, .. }) => format!("{}-{}", format_num(min), format_num(max)),
        None => String::new(),
    }
}

fn format_num(value: f64) -> String {
    if (value - value.round()).abs() < 1e-9 {
        format!("{}", value.round() as i64)
    } else {
        format!("{value}")
    }
}

pub fn settings_hint() -> String {
    [
        "theme:dark|white|system",
        "perf:light|medium|beauty",
        "tray:mini_player|show_window",
        "eq:id",
        "xfade:0-12,equal_power|linear|smooth",
        "qual:auto|sq|hq|uq",
        "wave_discovery/popularity/energy/mood/focus/cover:0-100",
        "ver:all|no_remixes|originals",
        "anc:library|recent|custom",
        "pre:default|discover|hits|underground",
        "era:all|new|fresh|classic",
        "dur:all|short|medium|long",
        "voc:all|vocal|instrumental",
        "lyr:word|line,bars|trap_nation",
        "voice:0.8-1.3,server|hybrid|pc|custom",
    ]
    .join(";")
}

pub fn shown_value(value: &SettingValue) -> Value {
    match value {
        SettingValue::Switch(on) => json!(if *on { "on" } else { "off" }),
        SettingValue::Choice(choice) => json!(choice),
        SettingValue::Number(n) => {
            if (*n - n.round()).abs() < 1e-9 {
                json!(n.round() as i64)
            } else {
                json!(n)
            }
        }
    }
}
