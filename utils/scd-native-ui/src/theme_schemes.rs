use scd_paint::{Color, FontFamily};
use scd_themes::look::ResolvedScheme;

use crate::color_math::{contrast_for, hsl_to_rgb, rgb_to_hsl, shift_lightness};
use crate::theme::{ThemeMode, ThemeRadii, ThemeTokens, ThemeWeights};

pub(crate) fn build_dark(
    accent: Color,
    bg: Color,
    font: FontFamily,
    weights: ThemeWeights,
    mode: ThemeMode,
) -> ThemeTokens {
    let ink = Color::WHITE;
    let accent_hi = shift_lightness(accent, 0.075);
    let shell_rgb = Color::rgb(
        bg.r.saturating_add(24),
        bg.g.saturating_add(25),
        bg.b.saturating_add(28),
    );
    let shell_alpha = if mode == ThemeMode::Translucent {
        0.80
    } else {
        0.97
    };
    ThemeTokens {
        scheme: ResolvedScheme::Dark,
        is_dark: true,
        font,
        radii: ThemeRadii {
            shell: 16.0,
            card: 11.0,
            cover: 8.0,
            app_icon: 7.0,
            row: 7.0,
            button: 7.0,
            seg_outer: 7.0,
            seg_inner: 5.0,
            badge: 4.0,
        },
        weights,
        ink,
        paper: bg,
        shade: Color::BLACK,
        shell_bg: shell_rgb.with_alpha(shell_alpha),
        shell_rim: Color::WHITE.with_alpha(0.14),
        shell_sheen: Color::WHITE.with_alpha(0.24),
        text: ink.with_alpha(0.94),
        muted: ink.with_alpha(0.56),
        subtle: ink.with_alpha(0.38),
        accent,
        accent_hi,
        accent_seek_start: accent_hi,
        accent_contrast: contrast_for(accent),
        pill_bg: ink.with_alpha(0.13),
        pill_hover: ink.with_alpha(0.20),
        pill_pressed: ink.with_alpha(0.26),
        pill_border: None,
        row_hover: ink.with_alpha(0.10),
        row_pressed: ink.with_alpha(0.16),
        card_bg: ink.with_alpha(0.06),
        card_border: ink.with_alpha(0.08),
        track_bg: ink.with_alpha(0.15),
        meter_bg: ink.with_alpha(0.15),
        sep: ink.with_alpha(0.11),
        seg_bg: ink.with_alpha(0.13),
        seg_active_bg: ink.with_alpha(0.22),
        seg_active_fg: ink.with_alpha(0.94),
        seg_active_shadow: Color::BLACK.with_alpha(0.28),
        play_bg_top: ink.with_alpha(0.94),
        play_bg_bot: ink.with_alpha(0.94),
        play_fg: bg,
        play_shadow: None,
        badge_fg: accent_hi,
        badge_bg: accent.with_alpha(0.16),
        xs_close_bg: ink.with_alpha(0.13),
        xs_close_hover: ink.with_alpha(0.22),
        eq_bg: Color::BLACK.with_alpha(0.62),
        cover_shadow: Color::BLACK.with_alpha(0.36),
        icon_shadow: accent.with_alpha(0.28),
        focus_ring: accent,
        ok: Color::rgb(48, 209, 88),
        bad: Color::rgb(255, 92, 92),
        warn: Color::rgb(251, 191, 36),
        info: Color::rgb(59, 130, 246),
        info_hi: Color::rgb(96, 165, 250),
        star_from: Color::rgb(245, 184, 61),
        star_to: Color::rgb(255, 107, 26),
        star_icon: Color::rgb(245, 184, 61),
    }
}

pub(crate) fn build_light(
    accent: Color,
    bg: Color,
    font: FontFamily,
    weights: ThemeWeights,
    mode: ThemeMode,
) -> ThemeTokens {
    let accent_hi = shift_lightness(accent, 0.075);
    let bg_chroma = bg.r.max(bg.g).max(bg.b) - bg.r.min(bg.g).min(bg.b);
    let (ah, asat, _) = rgb_to_hsl(accent);
    let ink = if bg_chroma >= 4 {
        hsl_to_rgb(ah, (asat * 0.78).min(0.55), 0.15)
    } else {
        Color::rgb(22, 20, 28)
    };
    let shade = if bg_chroma >= 4 {
        hsl_to_rgb(ah, (asat * 0.85).min(0.58), 0.37)
    } else {
        Color::BLACK
    };
    let shell_alpha = if mode == ThemeMode::Translucent {
        0.88
    } else {
        0.99
    };
    ThemeTokens {
        scheme: ResolvedScheme::White,
        is_dark: false,
        font,
        radii: ThemeRadii {
            shell: 16.0,
            card: 12.0,
            cover: 9.0,
            app_icon: 8.0,
            row: 8.0,
            button: 8.0,
            seg_outer: 8.0,
            seg_inner: 6.0,
            badge: 5.0,
        },
        weights,
        ink,
        paper: bg,
        shade,
        shell_bg: bg.with_alpha(shell_alpha),
        shell_rim: accent.with_alpha(0.18),
        shell_sheen: Color::WHITE.with_alpha(0.92),
        text: ink.with_alpha(0.94),
        muted: ink.with_alpha(0.62),
        subtle: ink.with_alpha(0.44),
        accent,
        accent_hi,
        accent_seek_start: shift_lightness(accent, 0.24),
        accent_contrast: contrast_for(accent),
        pill_bg: accent.with_alpha(0.08),
        pill_hover: accent.with_alpha(0.14),
        pill_pressed: accent.with_alpha(0.20),
        pill_border: Some(accent.with_alpha(0.16)),
        row_hover: accent.with_alpha(0.10),
        row_pressed: accent.with_alpha(0.17),
        card_bg: Color::WHITE.with_alpha(0.72),
        card_border: accent.with_alpha(0.16),
        track_bg: ink.with_alpha(0.12),
        meter_bg: ink.with_alpha(0.11),
        sep: accent.with_alpha(0.12),
        seg_bg: accent.with_alpha(0.09),
        seg_active_bg: Color::WHITE,
        seg_active_fg: accent,
        seg_active_shadow: shade.with_alpha(0.16),
        play_bg_top: accent_hi,
        play_bg_bot: accent,
        play_fg: contrast_for(accent),
        play_shadow: Some(accent.with_alpha(0.32)),
        badge_fg: accent,
        badge_bg: accent.with_alpha(0.13),
        xs_close_bg: ink.with_alpha(0.08),
        xs_close_hover: ink.with_alpha(0.15),
        eq_bg: ink.with_alpha(0.68),
        cover_shadow: shade.with_alpha(0.20),
        icon_shadow: accent.with_alpha(0.24),
        focus_ring: accent,
        ok: Color::rgb(21, 128, 61),
        bad: Color::rgb(220, 38, 38),
        warn: Color::rgb(180, 83, 9),
        info: Color::rgb(59, 130, 246),
        info_hi: Color::rgb(96, 165, 250),
        star_from: Color::rgb(245, 158, 11),
        star_to: Color::rgb(234, 88, 12),
        star_icon: Color::rgb(217, 119, 6),
    }
}
