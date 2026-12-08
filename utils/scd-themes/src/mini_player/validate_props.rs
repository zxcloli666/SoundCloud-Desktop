use std::collections::BTreeMap;

use crate::mini_player::color::validate_color_spec;
use crate::mini_player::limits::MINI_PLAYER_MAX_BLUR;
use crate::mini_player::types::{GlowSpec, ShadowSpec};
use crate::mini_player::types_layer::ClipSpec;
use crate::mini_player::types_slot::{SlotOverride, SlotStateStyle};
use crate::mini_player::validate_anim::validate_animations;
pub(crate) use crate::mini_player::validate_paint::{
    is_raster_asset_name, validate_border, validate_glows, validate_paint, validate_path_commands,
    validate_radii, validate_rect, validate_shadows, validate_stroke,
};

#[allow(clippy::too_many_arguments)]
pub(crate) fn validate_common_style(
    opacity: Option<f32>,
    blur: Option<f32>,
    backdrop_blur: Option<f32>,
    rotate: Option<f32>,
    shadows: &[ShadowSpec],
    glows: &[GlowSpec],
    clip: Option<&ClipSpec>,
    pal: &BTreeMap<String, String>,
    at: &str,
    errors: &mut Vec<String>,
) {
    if let Some(op) = opacity
        && (!op.is_finite() || !(0.0..=1.0).contains(&op))
    {
        errors.push(format!("{at}.opacity: must be within 0..=1"));
    }
    if let Some(b) = blur
        && (!b.is_finite() || !(0.0..=MINI_PLAYER_MAX_BLUR).contains(&b))
    {
        errors.push(format!(
            "{at}.blur: must be within 0..={MINI_PLAYER_MAX_BLUR}"
        ));
    }
    if let Some(b) = backdrop_blur
        && (!b.is_finite() || !(0.0..=MINI_PLAYER_MAX_BLUR).contains(&b))
    {
        errors.push(format!(
            "{at}.backdropBlur: must be within 0..={MINI_PLAYER_MAX_BLUR}"
        ));
    }
    if let Some(deg) = rotate
        && (!deg.is_finite() || !(-3600.0..=3600.0).contains(&deg))
    {
        errors.push(format!("{at}.rotate: must be finite degrees"));
    }
    validate_shadows(shadows, pal, &format!("{at}.shadows"), errors);
    validate_glows(glows, pal, &format!("{at}.glows"), errors);
    if let Some(c) = clip {
        match c {
            ClipSpec::Chassis => {}
            ClipSpec::Rect { rect } => validate_rect(rect, &format!("{at}.clip.rect"), errors),
            ClipSpec::RoundedRect { rect, radius } => {
                validate_rect(rect, &format!("{at}.clip.rect"), errors);
                validate_radii(radius, &format!("{at}.clip.radius"), errors);
            }
            ClipSpec::Path { commands } => {
                validate_path_commands(commands, &format!("{at}.clip.commands"), errors);
            }
        }
    }
}

pub(crate) fn validate_slot_override(
    ov: &SlotOverride,
    pal: &BTreeMap<String, String>,
    at: &str,
    errors: &mut Vec<String>,
) {
    if let Some(r) = &ov.rect {
        validate_rect(r, &format!("{at}.rect"), errors);
    }
    if let Some(sz) = &ov.size
        && (!sz.width.is_finite() || !sz.height.is_finite() || sz.width <= 0.0 || sz.height <= 0.0)
    {
        errors.push(format!("{at}.size: width and height must be positive"));
    }
    if let Some(r) = &ov.radius {
        validate_radii(r, &format!("{at}.radius"), errors);
    }
    if let Some(fill) = &ov.fill {
        validate_paint(fill, pal, &format!("{at}.fill"), errors);
    }
    if let Some(b) = &ov.border {
        validate_border(b, pal, &format!("{at}.border"), errors);
    }
    for (name, c) in [
        ("fg", &ov.fg),
        ("accent", &ov.accent),
        ("secondaryFg", &ov.secondary_fg),
    ] {
        if let Some(color) = c {
            validate_color_spec(color, pal, &format!("{at}.{name}"), errors);
        }
    }
    if let Some(bf) = &ov.bar_fill {
        validate_paint(bf, pal, &format!("{at}.barFill"), errors);
    }
    if let Some(tf) = &ov.track_fill {
        validate_paint(tf, pal, &format!("{at}.trackFill"), errors);
    }
    if let Some(fs) = ov.font_size
        && (!fs.is_finite() || !(6.0..=48.0).contains(&fs))
    {
        errors.push(format!("{at}.fontSize: must be within 6..=48"));
    }
    if let Some(fw) = ov.font_weight
        && !(100..=900).contains(&fw)
    {
        errors.push(format!("{at}.fontWeight: must be within 100..=900"));
    }
    if let Some(ls) = ov.letter_spacing
        && (!ls.is_finite() || !(-8.0..=16.0).contains(&ls))
    {
        errors.push(format!("{at}.letterSpacing: must be within -8..=16"));
    }
    validate_common_style(
        ov.opacity,
        ov.blur,
        ov.backdrop_blur,
        ov.rotate,
        ov.shadows.as_deref().unwrap_or(&[]),
        ov.glows.as_deref().unwrap_or(&[]),
        ov.clip.as_ref(),
        pal,
        at,
        errors,
    );
    for (name, st) in [
        ("hover", &ov.hover),
        ("pressed", &ov.pressed),
        ("active", &ov.active),
        ("playing", &ov.playing),
        ("paused", &ov.paused),
    ] {
        if let Some(s) = st {
            validate_state_style(s, pal, &format!("{at}.{name}"), errors);
        }
    }
    validate_animations(&ov.animations, pal, &format!("{at}.animations"), errors);
}

pub(crate) fn validate_state_style(
    st: &SlotStateStyle,
    pal: &BTreeMap<String, String>,
    at: &str,
    errors: &mut Vec<String>,
) {
    if let Some(op) = st.opacity
        && (!op.is_finite() || !(0.0..=1.0).contains(&op))
    {
        errors.push(format!("{at}.opacity: must be within 0..=1"));
    }
    if let Some(sc) = st.scale
        && (!sc.is_finite() || !(0.25..=2.0).contains(&sc))
    {
        errors.push(format!("{at}.scale: must be within 0.25..=2"));
    }
    for (name, v) in [
        ("translateX", st.translate_x),
        ("translateY", st.translate_y),
    ] {
        if let Some(val) = v
            && (!val.is_finite() || !(-64.0..=64.0).contains(&val))
        {
            errors.push(format!("{at}.{name}: must be within -64..=64"));
        }
    }
    if let Some(f) = &st.fill {
        validate_paint(f, pal, &format!("{at}.fill"), errors);
    }
    if let Some(b) = &st.border {
        validate_border(b, pal, &format!("{at}.border"), errors);
    }
    if let Some(g) = &st.glow {
        validate_glows(std::slice::from_ref(g), pal, &format!("{at}.glow"), errors);
    }
    if let Some(c) = &st.fg {
        validate_color_spec(c, pal, &format!("{at}.fg"), errors);
    }
}
