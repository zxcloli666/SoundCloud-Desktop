use std::collections::BTreeMap;

use scd_settings::{DesktopSettings, PerfMode, Scheme, ThemePreset};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::files::InstalledVersion;
use crate::fonts::build_font_slice;
use crate::rules::ThemeScheme;

pub const WHITE_BG: &str = "#f5f5f7";
const INK: &str = "#16141c";
const MAX_ACCENT_LUMINANCE: f64 = 0.3;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum ResolvedScheme {
    #[default]
    Dark,
    White,
}

impl From<ThemeScheme> for ResolvedScheme {
    fn from(value: ThemeScheme) -> Self {
        match value {
            ThemeScheme::Dark => Self::Dark,
            ThemeScheme::White => Self::White,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CoverPalette {
    #[serde(default)]
    #[ts(optional)]
    pub accent: Option<String>,
    #[serde(default)]
    #[ts(optional)]
    pub tint: Option<String>,
}

pub struct LookInput<'a> {
    pub settings: &'a DesktopSettings,
    pub active_theme: Option<&'a InstalledVersion>,
    pub system_scheme: ResolvedScheme,
    pub palette: Option<&'a CoverPalette>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct LookSlice {
    pub scheme: ResolvedScheme,
    pub preset: ThemePreset,
    pub perf_mode: PerfMode,
    pub accent: String,
    pub bg: String,
    pub from_theme: Option<String>,
    pub vars: BTreeMap<String, String>,
}

pub fn resolve_scheme(choice: Scheme, system: ResolvedScheme) -> ResolvedScheme {
    match choice {
        Scheme::Dark => ResolvedScheme::Dark,
        Scheme::White => ResolvedScheme::White,
        Scheme::System => system,
    }
}

pub fn fit_accent(hex: &str, scheme: ResolvedScheme) -> String {
    if scheme == ResolvedScheme::Dark {
        return hex.to_owned();
    }
    let Some((r, g, b)) = parse_rgb(hex) else {
        return hex.to_owned();
    };
    let lum = luminance(r, g, b);
    if lum <= MAX_ACCENT_LUMINANCE {
        return hex.to_owned();
    }
    let max_c = r.max(g).max(b);
    let min_c = r.min(g).min(b);
    if max_c - min_c < 40 {
        return INK.to_owned();
    }
    let scale = (MAX_ACCENT_LUMINANCE / lum).powf(1.0 / 2.2);
    let nr = (f64::from(r) * scale).round().clamp(0.0, 255.0) as u8;
    let ng = (f64::from(g) * scale).round().clamp(0.0, 255.0) as u8;
    let nb = (f64::from(b) * scale).round().clamp(0.0, 255.0) as u8;
    format!("#{nr:02x}{ng:02x}{nb:02x}")
}

pub fn compute_look(input: LookInput<'_>) -> LookSlice {
    let settings = input.settings;
    let theme = input.active_theme;
    let scheme = match theme {
        Some(active) => active
            .scheme
            .map_or(ResolvedScheme::Dark, ResolvedScheme::from),
        None => resolve_scheme(settings.scheme, input.system_scheme),
    };
    let user_accent = if settings.cover_accent {
        input
            .palette
            .and_then(|p| p.accent.as_deref())
            .filter(|hex| parse_rgb(hex).is_some())
            .unwrap_or(settings.accent_color.as_str())
    } else {
        settings.accent_color.as_str()
    };
    let accent = match theme.and_then(|t| t.accent.as_deref()) {
        Some(color) => color.to_owned(),
        None => fit_accent(user_accent, scheme),
    };
    let bg = match theme.and_then(|t| t.background.as_deref()) {
        Some(color) => color.to_owned(),
        None if scheme == ResolvedScheme::White => WHITE_BG.to_owned(),
        None => settings.bg_primary.clone(),
    };
    let font = build_font_slice(
        settings.interface_font,
        &settings.custom_font_name,
        &settings.custom_font_file,
        theme.and_then(|t| t.font.as_deref()),
        theme.map(|t| t.name.as_str()),
    );
    let vars = build_vars(&accent, &bg, &font.stack);
    LookSlice {
        scheme,
        preset: settings.theme_preset,
        perf_mode: settings.perf_mode,
        accent,
        bg,
        from_theme: theme.map(|t| t.name.clone()),
        vars,
    }
}

pub fn build_vars(accent: &str, bg: &str, font_stack: &str) -> BTreeMap<String, String> {
    let mut vars = BTreeMap::new();
    let (ar, ag, ab) = parse_rgb(accent).unwrap_or((255, 85, 0));
    let (br, bg_g, bb) = parse_rgb(bg).unwrap_or((8, 8, 10));
    let hover_r = ar.saturating_add(26);
    let hover_g = ag.saturating_add(26);
    let hover_b = ab.saturating_add(26);
    let lum = 0.299 * f64::from(ar) + 0.587 * f64::from(ag) + 0.114 * f64::from(ab);
    let contrast = if lum > 160.0 { "#000000" } else { "#ffffff" };

    vars.insert("--color-accent".to_owned(), accent.to_owned());
    vars.insert(
        "--color-accent-hover".to_owned(),
        format!("rgb({hover_r}, {hover_g}, {hover_b})"),
    );
    vars.insert("--accent-rgb".to_owned(), format!("{ar} {ag} {ab}"));
    vars.insert(
        "--color-accent-selection".to_owned(),
        format!("rgba({ar}, {ag}, {ab}, 0.3)"),
    );
    vars.insert("--color-accent-contrast".to_owned(), contrast.to_owned());
    vars.insert("--bg-primary".to_owned(), bg.to_owned());
    vars.insert(
        "--bg-titlebar".to_owned(),
        format!("rgba({br}, {bg_g}, {bb}, 0.95)"),
    );
    vars.insert("--font-sans".to_owned(), font_stack.to_owned());
    vars
}

fn parse_rgb(hex: &str) -> Option<(u8, u8, u8)> {
    let digits = hex.strip_prefix('#')?;
    if digits.len() != 6 || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let r = u8::from_str_radix(&digits[0..2], 16).ok()?;
    let g = u8::from_str_radix(&digits[2..4], 16).ok()?;
    let b = u8::from_str_radix(&digits[4..6], 16).ok()?;
    Some((r, g, b))
}

fn linear(channel: u8) -> f64 {
    let c = f64::from(channel) / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn luminance(r: u8, g: u8, b: u8) -> f64 {
    0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b)
}
