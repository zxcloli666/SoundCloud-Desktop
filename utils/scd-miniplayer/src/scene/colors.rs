use scd_native_ui::ThemeTokens;
use scd_paint::Color;

use crate::model::BACKDROP_BLUR_MIN_ALPHA;

pub(crate) struct DeckColors {
    pub chassis_top: Color,
    pub chassis_bot: Color,
    pub game_top: Color,
    pub game_bot: Color,
    pub ct_top: Color,
    pub ct_bot: Color,
    pub rim: Color,
    pub sheen: Color,
    pub ct_amber: Color,
    pub ct_amber_fg: Color,
    pub ct_amber_bg: Color,
    pub ct_amber_border: Color,
    pub bay_bg: Color,
    pub bay_border: Color,
    pub key_top: Color,
    pub key_bot: Color,
    pub key_border: Color,
    pub key_hover: Color,
    pub key_pressed: Color,
    pub key_fg: Color,
    pub key_shadow: Color,
    pub active_bg: Color,
    pub active_border: Color,
    pub active_fg: Color,
    pub danger_bg: Color,
    pub danger_border: Color,
    pub danger_fg: Color,
    pub divider: Color,
    pub bar_idle: Color,
    pub vol_seg_idle: Color,
    pub vol_seg_on: Color,
    pub upnext_bg: Color,
    pub upnext_hover: Color,
    pub upnext_border: Color,
    pub kbd_bg: Color,
    pub kbd_border: Color,
    pub kbd_fg: Color,
    pub grip_dot: Color,
    pub vu_bg: Color,
    pub vu_border: Color,
}

impl DeckColors {
    pub(crate) fn from_tokens(tokens: &ThemeTokens, alpha: f32, solid: bool) -> Self {
        let a = if solid { 1.0 } else { alpha.clamp(0.0, 1.0) };
        let fade = if solid {
            1.0
        } else {
            (a / BACKDROP_BLUR_MIN_ALPHA).clamp(0.0, 1.0)
        };
        if tokens.is_dark {
            dark_colors(tokens, a, fade, solid)
        } else {
            light_colors(tokens, a, fade, solid)
        }
    }
}

fn dark_colors(tokens: &ThemeTokens, a: f32, fade: f32, solid: bool) -> DeckColors {
    let p = tokens.paper;
    let top = Color::rgb(
        p.r.saturating_add(20),
        p.g.saturating_add(20),
        p.b.saturating_add(24),
    );
    let bot = Color::rgb(
        p.r.saturating_add(9),
        p.g.saturating_add(9),
        p.b.saturating_add(12),
    );
    let g_top = Color::rgb(
        p.r.saturating_add(10),
        p.g.saturating_add(12),
        p.b.saturating_add(16),
    );
    let g_bot = Color::rgb(
        p.r.saturating_add(4),
        p.g.saturating_add(5),
        p.b.saturating_add(8),
    );
    let ct_alpha = if solid { 0.90 } else { (a * 0.80).min(0.72) };
    DeckColors {
        chassis_top: top.with_alpha(if solid { 1.0 } else { (a * 0.975).min(0.98) }),
        chassis_bot: bot.with_alpha(if solid { 1.0 } else { (a * 1.075).min(0.99) }),
        game_top: g_top.with_alpha(if solid { 1.0 } else { (a * 1.06).min(0.95) }),
        game_bot: g_bot.with_alpha(if solid { 1.0 } else { (a * 1.12).min(0.97) }),
        ct_top: g_top.with_alpha(ct_alpha * 0.92),
        ct_bot: g_bot.with_alpha(ct_alpha),
        rim: Color::WHITE.with_alpha(0.14 * fade),
        sheen: Color::WHITE.with_alpha(0.24 * fade),
        ct_amber: Color::rgba(251, 191, 36, 158),
        ct_amber_fg: Color::rgb(252, 211, 77),
        ct_amber_bg: Color::rgba(251, 191, 36, 46),
        ct_amber_border: Color::rgba(251, 191, 36, 140),
        bay_bg: Color::BLACK.with_alpha(0.34 * fade),
        bay_border: Color::WHITE.with_alpha(0.08 * fade),
        key_top: Color::WHITE.with_alpha(0.075),
        key_bot: Color::WHITE.with_alpha(0.03),
        key_border: Color::WHITE.with_alpha(0.10),
        key_hover: Color::WHITE.with_alpha(0.14),
        key_pressed: Color::WHITE.with_alpha(0.20),
        key_fg: Color::WHITE.with_alpha(0.76),
        key_shadow: Color::BLACK.with_alpha(0.42),
        active_bg: tokens.accent.with_alpha(0.15),
        active_border: tokens.accent.with_alpha(0.38),
        active_fg: tokens.accent_hi,
        danger_bg: tokens.bad.with_alpha(0.16),
        danger_border: tokens.bad.with_alpha(0.38),
        danger_fg: tokens.bad,
        divider: Color::WHITE.with_alpha(0.10 * fade),
        bar_idle: Color::WHITE.with_alpha(0.18),
        vol_seg_idle: Color::WHITE.with_alpha(0.14),
        vol_seg_on: Color::WHITE.with_alpha(0.82),
        upnext_bg: Color::WHITE.with_alpha(0.045 * fade),
        upnext_hover: Color::WHITE.with_alpha(0.10),
        upnext_border: Color::WHITE.with_alpha(0.08 * fade),
        kbd_bg: Color::WHITE.with_alpha(0.12),
        kbd_border: Color::WHITE.with_alpha(0.24),
        kbd_fg: Color::WHITE.with_alpha(0.94),
        grip_dot: Color::WHITE.with_alpha(0.24),
        vu_bg: Color::rgba(8, 8, 12, 190),
        vu_border: Color::WHITE.with_alpha(0.16),
    }
}

fn light_colors(tokens: &ThemeTokens, a: f32, fade: f32, solid: bool) -> DeckColors {
    let p = tokens.paper;
    let ct_alpha = if solid { 0.90 } else { (a * 0.80).min(0.82) };
    DeckColors {
        chassis_top: Color::WHITE.with_alpha(if solid { 1.0 } else { (a * 1.05).min(0.96) }),
        chassis_bot: p.with_alpha(if solid { 1.0 } else { (a * 1.10).min(0.98) }),
        game_top: Color::WHITE.with_alpha(if solid { 1.0 } else { (a * 1.08).min(0.96) }),
        game_bot: p.with_alpha(if solid { 1.0 } else { (a * 1.12).min(0.98) }),
        ct_top: Color::WHITE.with_alpha(ct_alpha),
        ct_bot: p.with_alpha(ct_alpha),
        rim: tokens.accent.with_alpha(0.20 * fade),
        sheen: Color::WHITE.with_alpha(0.90 * fade),
        ct_amber: Color::rgba(217, 119, 6, 178),
        ct_amber_fg: Color::rgb(180, 83, 9),
        ct_amber_bg: Color::rgba(245, 158, 11, 40),
        ct_amber_border: Color::rgba(217, 119, 6, 130),
        bay_bg: tokens.ink.with_alpha(0.055 * fade),
        bay_border: tokens.accent.with_alpha(0.16 * fade),
        key_top: Color::WHITE.with_alpha(0.92),
        key_bot: p.with_alpha(0.84),
        key_border: tokens.accent.with_alpha(0.18),
        key_hover: tokens.accent.with_alpha(0.10),
        key_pressed: tokens.accent.with_alpha(0.18),
        key_fg: tokens.ink.with_alpha(0.76),
        key_shadow: tokens.shade.with_alpha(0.14),
        active_bg: tokens.accent.with_alpha(0.14),
        active_border: tokens.accent.with_alpha(0.38),
        active_fg: tokens.accent,
        danger_bg: tokens.bad.with_alpha(0.14),
        danger_border: tokens.bad.with_alpha(0.36),
        danger_fg: tokens.bad,
        divider: tokens.accent.with_alpha(0.15 * fade),
        bar_idle: tokens.ink.with_alpha(0.16),
        vol_seg_idle: tokens.ink.with_alpha(0.14),
        vol_seg_on: tokens.ink.with_alpha(0.78),
        upnext_bg: Color::WHITE.with_alpha(0.76 * fade),
        upnext_hover: tokens.accent.with_alpha(0.10),
        upnext_border: tokens.accent.with_alpha(0.18 * fade),
        kbd_bg: tokens.ink.with_alpha(0.08),
        kbd_border: tokens.ink.with_alpha(0.22),
        kbd_fg: tokens.ink.with_alpha(0.90),
        grip_dot: tokens.ink.with_alpha(0.26),
        vu_bg: Color::WHITE.with_alpha(0.86),
        vu_border: tokens.accent.with_alpha(0.24),
    }
}
