use scd_settings::{
    BACKGROUND_BLUR_MAX, BACKGROUND_BLUR_STEP, BACKGROUND_DIM_MAX, BACKGROUND_DIM_STEP,
    BACKGROUND_OPACITY_MAX, BACKGROUND_OPACITY_STEP, DECK_COVER_OPACITY_MAX,
    DECK_COVER_OPACITY_STEP, DEFAULT_ACCENT, DEFAULT_BACKGROUND_BLUR, DEFAULT_BACKGROUND_DIM,
    DEFAULT_BACKGROUND_OPACITY, DEFAULT_BG, DEFAULT_DECK_COVER_OPACITY, DEFAULT_ROTATION_MINUTES,
    DEFAULT_UI_SCALE, FONT_NAME_MAX, MINI_PLAYER_OPACITY_SLIDER_MIN, MINI_PLAYER_OPACITY_STEP,
    ROTATION_MINUTES, ThemePreset, UI_SCALE_MAX, UI_SCALE_MIN, UI_SCALE_STEP,
};
use scd_themes::fonts::{BUNDLED_FONTS, bundled_label, font_stack};
use scd_wallpaper::{WALLPAPER_COLORS, WallpaperSource};

use crate::ui_perf::TRAY_OPACITY_DEFAULT;

use super::types::{
    AppearanceMetaView, FontMetaView, PresetMetaView, SliderRange, WallpaperSourceMetaView,
};

const ACCENT_SWATCHES: [&str; 10] = [
    "#ff5500", "#ff3366", "#7c3aed", "#3b82f6", "#06b6d4", "#10b981", "#eab308", "#ef4444",
    "#f97316", "#8b5cf6",
];

const CATALOG_SEARCH_FROM: u32 = 12;

const THEME_GUIDE_URL: &str =
    "https://github.com/zxcloli666/SoundCloud-Desktop/blob/main/themes/README.md";

const WALLHAVEN_KEY_URL: &str = "https://wallhaven.cc/settings/account";

pub(crate) fn build_meta() -> AppearanceMetaView {
    let presets = ThemePreset::BUILTINS
        .into_iter()
        .filter_map(|id| {
            let (accent, bg, card) = id.preview()?;
            Some(PresetMetaView {
                id,
                accent: accent.to_owned(),
                bg: bg.to_owned(),
                card: card.to_owned(),
            })
        })
        .collect();
    let accents = ACCENT_SWATCHES.into_iter().map(str::to_owned).collect();
    let fonts = BUNDLED_FONTS
        .into_iter()
        .map(|id| FontMetaView {
            id,
            label: bundled_label(id).to_owned(),
            family: font_stack(id, ""),
        })
        .collect();
    let ui_scales = (UI_SCALE_MIN..=UI_SCALE_MAX)
        .step_by(usize::from(UI_SCALE_STEP))
        .collect();
    let wallpaper_sources = WallpaperSource::ALL
        .into_iter()
        .map(|id| WallpaperSourceMetaView {
            id,
            label: id.label().to_owned(),
            caps: id.caps(),
        })
        .collect();
    let wallpaper_colors = WALLPAPER_COLORS.into_iter().map(str::to_owned).collect();
    AppearanceMetaView {
        presets,
        accents,
        fonts,
        ui_scales,
        ui_scale_default: DEFAULT_UI_SCALE,
        wallpaper_dim: SliderRange {
            min: 0.0,
            max: BACKGROUND_DIM_MAX,
            step: BACKGROUND_DIM_STEP,
            default: DEFAULT_BACKGROUND_DIM,
        },
        wallpaper_opacity: SliderRange {
            min: 0.0,
            max: BACKGROUND_OPACITY_MAX,
            step: BACKGROUND_OPACITY_STEP,
            default: DEFAULT_BACKGROUND_OPACITY,
        },
        wallpaper_blur: SliderRange {
            min: 0.0,
            max: f64::from(BACKGROUND_BLUR_MAX),
            step: f64::from(BACKGROUND_BLUR_STEP),
            default: f64::from(DEFAULT_BACKGROUND_BLUR),
        },
        deck_cover_opacity: SliderRange {
            min: 0.0,
            max: DECK_COVER_OPACITY_MAX,
            step: DECK_COVER_OPACITY_STEP,
            default: DEFAULT_DECK_COVER_OPACITY,
        },
        mini_player_opacity: SliderRange {
            min: MINI_PLAYER_OPACITY_SLIDER_MIN,
            max: 1.0,
            step: MINI_PLAYER_OPACITY_STEP,
            default: TRAY_OPACITY_DEFAULT,
        },
        wallpaper_sources,
        wallpaper_colors,
        rotation_minutes: ROTATION_MINUTES.to_vec(),
        default_rotation_minutes: DEFAULT_ROTATION_MINUTES,
        default_accent: DEFAULT_ACCENT.to_owned(),
        default_bg: DEFAULT_BG.to_owned(),
        catalog_search_from: CATALOG_SEARCH_FROM,
        font_name_max: FONT_NAME_MAX as u32,
        theme_guide_url: THEME_GUIDE_URL.to_owned(),
        wallhaven_key_url: WALLHAVEN_KEY_URL.to_owned(),
        is_macos: cfg!(target_os = "macos"),
    }
}
