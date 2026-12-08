use scd_paint::{Color, FontFamily, FontWeight, Palette};
use scd_settings::InterfaceFont;
use scd_themes::fonts::FontSlice;
use scd_themes::look::{LookSlice, ResolvedScheme};

use crate::color_math::parse_hex;
use crate::theme_schemes::{build_dark, build_light};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThemeMode {
    #[default]
    Translucent,
    Opaque,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ThemeRadii {
    pub shell: f32,
    pub card: f32,
    pub cover: f32,
    pub app_icon: f32,
    pub row: f32,
    pub button: f32,
    pub seg_outer: f32,
    pub seg_inner: f32,
    pub badge: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThemeWeights {
    pub body: FontWeight,
    pub medium: FontWeight,
    pub pill: FontWeight,
    pub semibold: FontWeight,
    pub bold: FontWeight,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ThemeTokens {
    pub scheme: ResolvedScheme,
    pub is_dark: bool,
    pub font: FontFamily,
    pub radii: ThemeRadii,
    pub weights: ThemeWeights,
    pub ink: Color,
    pub paper: Color,
    pub shade: Color,
    pub shell_bg: Color,
    pub shell_rim: Color,
    pub shell_sheen: Color,
    pub text: Color,
    pub muted: Color,
    pub subtle: Color,
    pub accent: Color,
    pub accent_hi: Color,
    pub accent_seek_start: Color,
    pub accent_contrast: Color,
    pub pill_bg: Color,
    pub pill_hover: Color,
    pub pill_pressed: Color,
    pub pill_border: Option<Color>,
    pub row_hover: Color,
    pub row_pressed: Color,
    pub card_bg: Color,
    pub card_border: Color,
    pub track_bg: Color,
    pub meter_bg: Color,
    pub sep: Color,
    pub seg_bg: Color,
    pub seg_active_bg: Color,
    pub seg_active_fg: Color,
    pub seg_active_shadow: Color,
    pub play_bg_top: Color,
    pub play_bg_bot: Color,
    pub play_fg: Color,
    pub play_shadow: Option<Color>,
    pub badge_fg: Color,
    pub badge_bg: Color,
    pub xs_close_bg: Color,
    pub xs_close_hover: Color,
    pub eq_bg: Color,
    pub cover_shadow: Color,
    pub icon_shadow: Color,
    pub focus_ring: Color,
    pub ok: Color,
    pub bad: Color,
    pub warn: Color,
    pub info: Color,
    pub info_hi: Color,
    pub star_from: Color,
    pub star_to: Color,
    pub star_icon: Color,
}

impl ThemeTokens {
    pub fn default_dark(mode: ThemeMode) -> Self {
        let look = LookSlice {
            scheme: ResolvedScheme::Dark,
            preset: Default::default(),
            perf_mode: Default::default(),
            accent: "#ff5500".to_owned(),
            bg: "#08080a".to_owned(),
            from_theme: None,
            vars: Default::default(),
        };
        let font = FontSlice {
            font: InterfaceFont::System,
            family: String::new(),
            stack: String::new(),
            custom_name: String::new(),
            custom_file: String::new(),
            custom_url: None,
            overridden_by_theme: None,
        };
        Self::from_look(&look, &font, FontFamily::SansSerif, mode)
    }

    pub fn from_look(
        look: &LookSlice,
        font_slice: &FontSlice,
        font: FontFamily,
        mode: ThemeMode,
    ) -> Self {
        let is_dark = look.scheme == ResolvedScheme::Dark;
        let accent = parse_hex(&look.accent).unwrap_or(Color::rgb(255, 85, 0));
        let bg = parse_hex(&look.bg).unwrap_or(if is_dark {
            Color::rgb(8, 8, 10)
        } else {
            Color::rgb(245, 245, 247)
        });
        let rounded_display = matches!(
            font_slice.font,
            InterfaceFont::Nunito | InterfaceFont::Comfortaa
        );
        let weights = if !is_dark && rounded_display {
            ThemeWeights {
                body: FontWeight::BOLD,
                medium: FontWeight::BOLD,
                pill: FontWeight::BOLD,
                semibold: FontWeight::EXTRABOLD,
                bold: FontWeight::EXTRABOLD,
            }
        } else {
            ThemeWeights {
                body: FontWeight(450),
                medium: FontWeight::MEDIUM,
                pill: FontWeight(550),
                semibold: FontWeight::SEMIBOLD,
                bold: FontWeight::BOLD,
            }
        };
        if is_dark {
            build_dark(accent, bg, font, weights, mode)
        } else {
            build_light(accent, bg, font, weights, mode)
        }
    }

    pub fn to_palette(&self) -> Palette {
        Palette {
            background: self.shell_bg,
            surface: self.card_bg,
            text: self.text,
            text_muted: self.muted,
            accent: self.accent,
            cover: self.accent,
            border: self.card_border,
            ..Default::default()
        }
    }
}
