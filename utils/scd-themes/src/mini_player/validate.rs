use std::collections::BTreeMap;

use serde_json::Value;

use crate::mini_player::color::{is_palette_key, parse_hex_rgba, validate_color_spec};
use crate::mini_player::limits::{
    MINI_PLAYER_MAX_BLEED, MINI_PLAYER_MAX_BYTES, MINI_PLAYER_MAX_DEFINED_LAYERS,
    MINI_PLAYER_MAX_HEIGHT, MINI_PLAYER_MAX_PALETTE_ENTRIES, MINI_PLAYER_MAX_WIDTH,
    MINI_PLAYER_MIN_HEIGHT, MINI_PLAYER_MIN_WIDTH, MINI_PLAYER_SCHEMA_VERSION,
};
use crate::mini_player::types::{
    BleedSpec, MiniPlayerTheme, SceneStateOverride, WindowShape, WindowSpec,
};
use crate::mini_player::types_slot::DeckColorsOverride;
use crate::mini_player::validate_decor::{check_unknown_decor_keys, validate_decor_list};
use crate::mini_player::validate_props::{
    validate_border, validate_glows, validate_paint, validate_path_commands, validate_radii,
    validate_shadows,
};
use crate::mini_player::validate_slots::validate_variants_and_slots;

pub fn parse_mini_player_json(bytes: &[u8]) -> Result<MiniPlayerTheme, Vec<String>> {
    if bytes.len() > MINI_PLAYER_MAX_BYTES {
        return Err(vec![format!(
            "mini-player.json is {} bytes, limit is {} bytes",
            bytes.len(),
            MINI_PLAYER_MAX_BYTES
        )]);
    }
    let text = std::str::from_utf8(bytes)
        .map_err(|_| vec!["mini-player.json is not valid UTF-8".to_owned()])?;
    let raw: Value = serde_json::from_str(text)
        .map_err(|err| vec![format!("mini-player.json invalid JSON: {err}")])?;
    let mut key_errors = Vec::new();
    check_unknown_decor_keys(&raw, &mut key_errors);
    if !key_errors.is_empty() {
        return Err(key_errors);
    }
    serde_json::from_value::<MiniPlayerTheme>(raw)
        .map_err(|err| vec![format!("mini-player.json schema error: {err}")])
}

pub fn validate_theme_structure(theme: &MiniPlayerTheme) -> Vec<String> {
    let mut errors = Vec::new();
    if theme.version != MINI_PLAYER_SCHEMA_VERSION {
        errors.push(format!(
            "version must be {}, got {}",
            MINI_PLAYER_SCHEMA_VERSION, theme.version
        ));
    }
    if theme.palette.len() > MINI_PLAYER_MAX_PALETTE_ENTRIES {
        errors.push(format!(
            "palette has {} entries, limit is {}",
            theme.palette.len(),
            MINI_PLAYER_MAX_PALETTE_ENTRIES
        ));
    }
    for (k, v) in &theme.palette {
        if !is_palette_key(k) {
            errors.push(format!("palette.{k}: invalid palette key"));
        }
        if parse_hex_rgba(v).is_none() {
            errors.push(format!("palette.{k}: must be #rrggbb or #rrggbbaa"));
        }
    }

    let pal = &theme.palette;
    validate_window(&theme.window, pal, "window", &mut errors);
    if let Some(colors) = &theme.colors {
        validate_deck_colors(colors, pal, "colors", &mut errors);
    }
    let mut defined_layers = 0usize;
    validate_decor_list(
        &theme.decor_under,
        pal,
        "decorUnder",
        0,
        &mut defined_layers,
        &mut errors,
    );
    validate_decor_list(
        &theme.decor_over,
        pal,
        "decorOver",
        0,
        &mut defined_layers,
        &mut errors,
    );

    let state_list: &[(&str, Option<&SceneStateOverride>)] = &[
        ("states.playing", theme.states.playing.as_ref()),
        ("states.paused", theme.states.paused.as_ref()),
        ("states.game", theme.states.game.as_ref()),
        ("states.gameCompact", theme.states.game_compact.as_ref()),
        ("states.gameFull", theme.states.game_full.as_ref()),
        ("states.clickThrough", theme.states.click_through.as_ref()),
    ];
    for &(prefix, maybe) in state_list {
        let Some(ov) = maybe else { continue };
        if let Some(win) = &ov.window {
            validate_window(win, pal, &format!("{prefix}.window"), &mut errors);
        }
        if let Some(colors) = &ov.colors {
            validate_deck_colors(colors, pal, &format!("{prefix}.colors"), &mut errors);
        }
        if let Some(under) = &ov.decor_under {
            validate_decor_list(
                under,
                pal,
                &format!("{prefix}.decorUnder"),
                0,
                &mut defined_layers,
                &mut errors,
            );
        }
        if let Some(over) = &ov.decor_over {
            validate_decor_list(
                over,
                pal,
                &format!("{prefix}.decorOver"),
                0,
                &mut defined_layers,
                &mut errors,
            );
        }
    }
    if defined_layers > MINI_PLAYER_MAX_DEFINED_LAYERS {
        errors.push(format!(
            "total defined decor layers {defined_layers} exceeds limit {MINI_PLAYER_MAX_DEFINED_LAYERS}"
        ));
    }

    validate_variants_and_slots(theme, &mut errors);
    errors
}

fn validate_window(
    win: &WindowSpec,
    pal: &BTreeMap<String, String>,
    at: &str,
    errors: &mut Vec<String>,
) {
    if let Some(w) = win.width
        && (!w.is_finite() || !(MINI_PLAYER_MIN_WIDTH..=MINI_PLAYER_MAX_WIDTH).contains(&w))
    {
        errors.push(format!(
            "{at}.width must be within {MINI_PLAYER_MIN_WIDTH}..={MINI_PLAYER_MAX_WIDTH}"
        ));
    }
    if let Some(h) = win.height
        && (!h.is_finite() || !(MINI_PLAYER_MIN_HEIGHT..=MINI_PLAYER_MAX_HEIGHT).contains(&h))
    {
        errors.push(format!(
            "{at}.height must be within {MINI_PLAYER_MIN_HEIGHT}..={MINI_PLAYER_MAX_HEIGHT}"
        ));
    }
    if let Some(bleed) = &win.bleed {
        validate_bleed(bleed, &format!("{at}.bleed"), errors);
    }
    if let Some(shape) = &win.shape {
        match shape {
            WindowShape::RoundedRect { radius } => {
                validate_radii(radius, &format!("{at}.shape.radius"), errors);
            }
            WindowShape::Path { commands } => {
                validate_path_commands(commands, &format!("{at}.shape.commands"), errors);
            }
            WindowShape::Rect | WindowShape::Pill => {}
        }
    }
    if let Some(fill) = &win.fill {
        validate_paint(fill, pal, &format!("{at}.fill"), errors);
    }
    if let Some(border) = &win.border {
        validate_border(border, pal, &format!("{at}.border"), errors);
    }
    if let Some(shadows) = &win.shadows {
        validate_shadows(shadows, pal, &format!("{at}.shadows"), errors);
    }
    if let Some(glows) = &win.glows {
        validate_glows(glows, pal, &format!("{at}.glows"), errors);
    }
}

fn validate_bleed(bleed: &BleedSpec, at: &str, errors: &mut Vec<String>) {
    let e = bleed.edges();
    for (edge, v) in [
        ("top", e.top),
        ("right", e.right),
        ("bottom", e.bottom),
        ("left", e.left),
    ] {
        if !v.is_finite() || !(0.0..=MINI_PLAYER_MAX_BLEED).contains(&v) {
            errors.push(format!(
                "{at}.{edge} must be within 0..={MINI_PLAYER_MAX_BLEED}"
            ));
        }
    }
}

fn validate_deck_colors(
    colors: &DeckColorsOverride,
    pal: &BTreeMap<String, String>,
    at: &str,
    errors: &mut Vec<String>,
) {
    let fields: &[(&str, &Option<String>)] = &[
        ("rim", &colors.rim),
        ("sheen", &colors.sheen),
        ("bayBg", &colors.bay_bg),
        ("bayBorder", &colors.bay_border),
        ("keyTop", &colors.key_top),
        ("keyBot", &colors.key_bot),
        ("keyBorder", &colors.key_border),
        ("keyHover", &colors.key_hover),
        ("keyPressed", &colors.key_pressed),
        ("keyFg", &colors.key_fg),
        ("keyShadow", &colors.key_shadow),
        ("activeBg", &colors.active_bg),
        ("activeBorder", &colors.active_border),
        ("activeFg", &colors.active_fg),
        ("divider", &colors.divider),
        ("barIdle", &colors.bar_idle),
        ("volSegIdle", &colors.vol_seg_idle),
        ("volSegOn", &colors.vol_seg_on),
        ("upnextBg", &colors.upnext_bg),
        ("upnextHover", &colors.upnext_hover),
        ("upnextBorder", &colors.upnext_border),
        ("gripDot", &colors.grip_dot),
        ("vuBg", &colors.vu_bg),
        ("vuBorder", &colors.vu_border),
    ];
    for &(name, val) in fields {
        if let Some(c) = val {
            validate_color_spec(c, pal, &format!("{at}.{name}"), errors);
        }
    }
}
