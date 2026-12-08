use std::collections::BTreeMap;

use crate::mini_player::color::validate_color_spec;
use crate::mini_player::limits::{
    MINI_PLAYER_MAX_GLOWS, MINI_PLAYER_MAX_PATH_COMMANDS, MINI_PLAYER_MAX_SHADOW_BLUR,
    MINI_PLAYER_MAX_SHADOWS,
};
use crate::mini_player::types::{
    BorderSpec, ComplexPaintSpec, DashSpec, GlowSpec, GradientStopSpec, PaintSpec, RadiiSpec,
    RectSpec, ShadowSpec,
};
use crate::mini_player::types_layer::{PathCmd, StrokeSpec};
use crate::rules::is_theme_asset_name;

pub(crate) fn validate_paint(
    paint: &PaintSpec,
    pal: &BTreeMap<String, String>,
    at: &str,
    errors: &mut Vec<String>,
) {
    match paint {
        PaintSpec::Color(c) => validate_color_spec(c, pal, at, errors),
        PaintSpec::Complex(ComplexPaintSpec::None) => {}
        PaintSpec::Complex(ComplexPaintSpec::Solid { color }) => {
            validate_color_spec(color, pal, &format!("{at}.color"), errors);
        }
        PaintSpec::Complex(ComplexPaintSpec::Linear { start, end, stops }) => {
            if !start.iter().chain(end.iter()).all(|v| v.is_finite()) {
                errors.push(format!("{at}: gradient coordinates must be finite"));
            }
            validate_stops(stops, pal, at, errors);
        }
        PaintSpec::Complex(ComplexPaintSpec::Radial {
            center,
            radius,
            focal,
            stops,
        }) => {
            if !center.iter().all(|v| v.is_finite()) || !radius.is_finite() || *radius <= 0.0 {
                errors.push(format!("{at}: radial gradient center/radius invalid"));
            }
            if let Some(f) = focal
                && !f.iter().all(|v| v.is_finite())
            {
                errors.push(format!("{at}.focal: must be finite"));
            }
            validate_stops(stops, pal, at, errors);
        }
        PaintSpec::Complex(ComplexPaintSpec::Image { asset, opacity, .. }) => {
            if !is_raster_asset_name(asset) {
                errors.push(format!(
                    "{at}.asset: '{asset}' must be a valid png/jpg/jpeg/webp asset"
                ));
            }
            if let Some(op) = opacity
                && (!op.is_finite() || !(0.0..=1.0).contains(op))
            {
                errors.push(format!("{at}.opacity: must be within 0..=1"));
            }
        }
    }
}

fn validate_stops(
    stops: &[GradientStopSpec],
    pal: &BTreeMap<String, String>,
    at: &str,
    errors: &mut Vec<String>,
) {
    if stops.len() < 2 || stops.len() > 12 {
        errors.push(format!("{at}.stops: must have 2..=12 gradient stops"));
        return;
    }
    for (idx, stop) in stops.iter().enumerate() {
        if !stop.offset.is_finite() || !(0.0..=1.0).contains(&stop.offset) {
            errors.push(format!("{at}.stops[{idx}].offset: must be in 0..=1"));
        }
        validate_color_spec(
            &stop.color,
            pal,
            &format!("{at}.stops[{idx}].color"),
            errors,
        );
    }
}

pub(crate) fn validate_border(
    border: &BorderSpec,
    pal: &BTreeMap<String, String>,
    at: &str,
    errors: &mut Vec<String>,
) {
    if !border.width.is_finite() || !(0.0..=16.0).contains(&border.width) {
        errors.push(format!("{at}.width: must be within 0..=16"));
    }
    validate_paint(&border.paint, pal, &format!("{at}.paint"), errors);
    if let Some(d) = &border.dash {
        validate_dash(d, &format!("{at}.dash"), errors);
    }
}

pub(crate) fn validate_stroke(
    stroke: &StrokeSpec,
    pal: &BTreeMap<String, String>,
    at: &str,
    errors: &mut Vec<String>,
) {
    if !stroke.width.is_finite() || !(0.0..=24.0).contains(&stroke.width) {
        errors.push(format!("{at}.width: must be within 0..=24"));
    }
    validate_paint(&stroke.paint, pal, &format!("{at}.paint"), errors);
    if let Some(d) = &stroke.dash {
        validate_dash(d, &format!("{at}.dash"), errors);
    }
}

fn validate_dash(dash: &DashSpec, at: &str, errors: &mut Vec<String>) {
    if dash.intervals.is_empty()
        || dash.intervals.len() > 8
        || !dash.intervals.iter().all(|v| v.is_finite() && *v > 0.0)
        || !dash.phase.is_finite()
    {
        errors.push(format!("{at}: invalid dash pattern"));
    }
}

pub(crate) fn validate_shadows(
    shadows: &[ShadowSpec],
    pal: &BTreeMap<String, String>,
    at: &str,
    errors: &mut Vec<String>,
) {
    if shadows.len() > MINI_PLAYER_MAX_SHADOWS {
        errors.push(format!(
            "{at}: {} shadows exceeds limit {MINI_PLAYER_MAX_SHADOWS}",
            shadows.len()
        ));
    }
    for (idx, sh) in shadows.iter().enumerate() {
        let loc = format!("{at}[{idx}]");
        if !sh.offset_x.is_finite()
            || !sh.offset_y.is_finite()
            || !sh.blur.is_finite()
            || !sh.spread.is_finite()
            || !(0.0..=MINI_PLAYER_MAX_SHADOW_BLUR).contains(&sh.blur)
            || !(-20.0..=20.0).contains(&sh.spread)
        {
            errors.push(format!(
                "{loc}: shadow blur must be 0..={MINI_PLAYER_MAX_SHADOW_BLUR} and spread -20..=20"
            ));
        }
        validate_color_spec(&sh.color, pal, &format!("{loc}.color"), errors);
    }
}

pub(crate) fn validate_glows(
    glows: &[GlowSpec],
    pal: &BTreeMap<String, String>,
    at: &str,
    errors: &mut Vec<String>,
) {
    if glows.len() > MINI_PLAYER_MAX_GLOWS {
        errors.push(format!(
            "{at}: {} glows exceeds limit {MINI_PLAYER_MAX_GLOWS}",
            glows.len()
        ));
    }
    for (idx, gl) in glows.iter().enumerate() {
        let loc = format!("{at}[{idx}]");
        if !gl.radius.is_finite()
            || !gl.spread.is_finite()
            || !(0.0..=MINI_PLAYER_MAX_SHADOW_BLUR).contains(&gl.radius)
            || !(-20.0..=20.0).contains(&gl.spread)
        {
            errors.push(format!(
                "{loc}: glow radius must be 0..={MINI_PLAYER_MAX_SHADOW_BLUR} and spread -20..=20"
            ));
        }
        validate_color_spec(&gl.color, pal, &format!("{loc}.color"), errors);
    }
}

pub(crate) fn validate_rect(rect: &RectSpec, at: &str, errors: &mut Vec<String>) {
    if !rect.x.is_finite()
        || !rect.y.is_finite()
        || !rect.width.is_finite()
        || !rect.height.is_finite()
        || rect.width <= 0.0
        || rect.height <= 0.0
    {
        errors.push(format!(
            "{at}: rect must have finite coords and positive size"
        ));
    }
}

pub(crate) fn validate_radii(radii: &RadiiSpec, at: &str, errors: &mut Vec<String>) {
    for r in radii.corners() {
        if !r.is_finite() || !(0.0..=999.0).contains(&r) {
            errors.push(format!("{at}: radius must be within 0..=999"));
            break;
        }
    }
}

pub(crate) fn validate_path_commands(cmds: &[PathCmd], at: &str, errors: &mut Vec<String>) {
    if cmds.is_empty() || cmds.len() > MINI_PLAYER_MAX_PATH_COMMANDS {
        errors.push(format!(
            "{at}: path must have 1..={MINI_PLAYER_MAX_PATH_COMMANDS} commands"
        ));
        return;
    }
    for (idx, cmd) in cmds.iter().enumerate() {
        let ok = match *cmd {
            PathCmd::Move { x, y } | PathCmd::Line { x, y } => x.is_finite() && y.is_finite(),
            PathCmd::Quad { cx, cy, x, y } => {
                cx.is_finite() && cy.is_finite() && x.is_finite() && y.is_finite()
            }
            PathCmd::Cubic {
                c1x,
                c1y,
                c2x,
                c2y,
                x,
                y,
            } => {
                c1x.is_finite()
                    && c1y.is_finite()
                    && c2x.is_finite()
                    && c2y.is_finite()
                    && x.is_finite()
                    && y.is_finite()
            }
            PathCmd::Close => true,
        };
        if !ok {
            errors.push(format!("{at}[{idx}]: path coordinates must be finite"));
            break;
        }
    }
}

pub(crate) fn is_raster_asset_name(name: &str) -> bool {
    is_theme_asset_name(name)
        && matches!(
            name.rsplit_once('.').map(|(_, ext)| ext),
            Some("png" | "jpg" | "jpeg" | "webp")
        )
}
