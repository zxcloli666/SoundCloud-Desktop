use std::collections::{BTreeMap, HashSet};

use crate::folders::clean_folders;
use crate::hotkeys;
use crate::pins::{clean_artists, clean_playlists};
use crate::types::{
    DEFAULT_ACCENT, DEFAULT_BG, DEFAULT_OBS_PORT, DEFAULT_ROTATION_MINUTES, DesktopSettings,
};

pub const UI_SCALE_MIN: u16 = 80;
pub const UI_SCALE_MAX: u16 = 130;
pub const UI_SCALE_STEP: u16 = 10;
pub const BACKGROUND_OPACITY_MAX: f64 = 0.7;
pub const BACKGROUND_OPACITY_STEP: f64 = 0.01;
pub const BACKGROUND_DIM_MAX: f64 = 0.85;
pub const BACKGROUND_DIM_STEP: f64 = 0.01;
pub const BACKGROUND_BLUR_MAX: u8 = 40;
pub const BACKGROUND_BLUR_STEP: u8 = 1;
pub const DECK_COVER_OPACITY_MAX: f64 = 1.0;
pub const DECK_COVER_OPACITY_STEP: f64 = 0.05;
pub const MINI_PLAYER_OPACITY_MIN: f64 = 0.0;
pub const MINI_PLAYER_OPACITY_SLIDER_MIN: f64 = 0.0;
pub const MINI_PLAYER_OPACITY_STEP: f64 = 0.01;
pub const ROTATION_MINUTES: [u16; 5] = [1, 5, 15, 30, 60];
pub const OBS_PORT_MIN: u16 = 1024;
pub const FONT_NAME_MAX: usize = 64;

pub fn normalize(settings: &mut DesktopSettings) {
    settings.accent_color = clean_hex(&settings.accent_color, DEFAULT_ACCENT);
    settings.bg_primary = clean_hex(&settings.bg_primary, DEFAULT_BG);
    settings.background_opacity = clamp_unit(settings.background_opacity, BACKGROUND_OPACITY_MAX);
    settings.background_dim = clamp_unit(settings.background_dim, BACKGROUND_DIM_MAX);
    settings.background_blur = settings.background_blur.min(BACKGROUND_BLUR_MAX);
    settings.wallpaper_rotation_names = clean_names(&settings.wallpaper_rotation_names);
    if !ROTATION_MINUTES.contains(&settings.wallpaper_rotation_minutes) {
        settings.wallpaper_rotation_minutes = DEFAULT_ROTATION_MINUTES;
    }
    settings.ui_scale = snap_ui_scale(settings.ui_scale);
    settings.mini_player_opacity = settings
        .mini_player_opacity
        .filter(|value| value.is_finite())
        .map(|value| value.clamp(MINI_PLAYER_OPACITY_MIN, 1.0));
    settings.track_columns.clamp();
    settings.pinned_playlists = clean_playlists(std::mem::take(&mut settings.pinned_playlists));
    settings.pinned_artists = clean_artists(std::mem::take(&mut settings.pinned_artists));
    settings.custom_font_name = clean_font_name(&settings.custom_font_name);
    settings.layouts.clean_all();
    settings.deck_cover_opacity = clamp_unit(settings.deck_cover_opacity, 1.0);
    hotkeys::clean_map(&mut settings.global_hotkeys);
    if !port_is_valid(settings.obs_port) {
        settings.obs_port = DEFAULT_OBS_PORT;
    }
    settings.playlist_folders = clean_folders(std::mem::take(&mut settings.playlist_folders));
    settings.local_hotkeys = clean_local_hotkeys(std::mem::take(&mut settings.local_hotkeys));
    settings.skipped_update_version = settings
        .skipped_update_version
        .take()
        .map(|v| v.trim().to_owned())
        .filter(|v| !v.is_empty());
}

fn clean_local_hotkeys(map: BTreeMap<String, String>) -> BTreeMap<String, String> {
    map.into_iter()
        .filter_map(|(k, v)| {
            let key = k.trim().to_owned();
            (!key.is_empty()).then(|| (key, v.trim().to_owned()))
        })
        .collect()
}

pub fn port_is_valid(port: u16) -> bool {
    port >= OBS_PORT_MIN
}

fn clamp_unit(value: f64, max: f64) -> f64 {
    if value.is_finite() {
        value.clamp(0.0, max)
    } else {
        0.0
    }
}

fn snap_ui_scale(value: u16) -> u16 {
    let step = u32::from(UI_SCALE_STEP);
    let snapped = (u32::from(value) + step / 2) / step * step;
    snapped.clamp(u32::from(UI_SCALE_MIN), u32::from(UI_SCALE_MAX)) as u16
}

pub fn parse_hex(value: &str) -> Option<String> {
    let lower = value.trim().to_ascii_lowercase();
    let digits = lower.strip_prefix('#')?;
    (digits.len() == 6 && digits.bytes().all(|b| b.is_ascii_hexdigit())).then_some(lower)
}

fn clean_hex(value: &str, fallback: &str) -> String {
    parse_hex(value).unwrap_or_else(|| fallback.to_owned())
}

fn clean_names(names: &[String]) -> Vec<String> {
    let mut seen = HashSet::new();
    names
        .iter()
        .map(|name| name.trim())
        .filter(|name| !name.is_empty() && seen.insert(*name))
        .map(str::to_owned)
        .collect()
}

pub fn clean_font_name(name: &str) -> String {
    let stripped: String = name
        .chars()
        .filter(|c| {
            !matches!(
                c,
                '"' | '\'' | '`' | ';' | '{' | '}' | '(' | ')' | '\\' | '<' | '>'
            )
        })
        .collect();
    let collapsed = stripped.split_whitespace().collect::<Vec<_>>().join(" ");
    collapsed
        .chars()
        .take(FONT_NAME_MAX)
        .collect::<String>()
        .trim()
        .to_owned()
}
