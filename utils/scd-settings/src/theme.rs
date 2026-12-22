use crate::enums::{PerfMode, ThemePreset};
use crate::normalize::parse_hex;
use crate::types::DesktopSettings;

pub(crate) fn set_accent(settings: &mut DesktopSettings, color: &str) -> Result<(), String> {
    settings.accent_color = parse_hex(color).ok_or("accent color must be #rrggbb")?;
    settings.theme_preset = ThemePreset::Custom;
    settings.cover_accent = false;
    Ok(())
}

pub(crate) fn set_background(settings: &mut DesktopSettings, color: &str) -> Result<(), String> {
    settings.bg_primary = parse_hex(color).ok_or("background color must be #rrggbb")?;
    settings.theme_preset = ThemePreset::Custom;
    settings.cover_tint = false;
    Ok(())
}

pub(crate) fn set_preset(settings: &mut DesktopSettings, preset: ThemePreset) {
    settings.theme_preset = preset;
    settings.cover_accent = false;
    settings.cover_tint = false;
    if let Some((accent, bg)) = preset.colors() {
        settings.accent_color = accent.to_owned();
        settings.bg_primary = bg.to_owned();
    }
}

pub(crate) fn set_perf_mode(settings: &mut DesktopSettings, mode: PerfMode) {
    settings.perf_mode = mode;
    settings.perf_mode_user_set = true;
}

pub(crate) fn reset(settings: &mut DesktopSettings) {
    let defaults = DesktopSettings::default();
    settings.scheme = defaults.scheme;
    settings.accent_color = defaults.accent_color;
    settings.bg_primary = defaults.bg_primary;
    settings.theme_preset = defaults.theme_preset;
    settings.background_image = defaults.background_image;
    settings.background_opacity = defaults.background_opacity;
    settings.background_dim = defaults.background_dim;
    settings.background_blur = defaults.background_blur;
    settings.wallpaper_rotation = defaults.wallpaper_rotation;
    settings.wallpaper_rotation_names = defaults.wallpaper_rotation_names;
    settings.wallpaper_rotation_minutes = defaults.wallpaper_rotation_minutes;
    settings.wallpaper_rotation_order = defaults.wallpaper_rotation_order;
    settings.interface_font = defaults.interface_font;
    settings.custom_font_name = defaults.custom_font_name;
    settings.custom_font_file = defaults.custom_font_file;
    settings.cover_tint = defaults.cover_tint;
    settings.cover_accent = defaults.cover_accent;
}
