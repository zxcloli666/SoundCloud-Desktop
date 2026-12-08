use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use crate::mini_player::color::validate_color_spec;
use crate::mini_player::limits::{MINI_PLAYER_MAX_GROUP_DEPTH, MINI_PLAYER_MAX_TEXT_CHARS};
use crate::mini_player::types_layer::{DecorKind, DecorLayer};
use crate::mini_player::validate_anim::validate_animations;
use crate::mini_player::validate_props::{
    is_raster_asset_name, validate_border, validate_common_style, validate_paint,
    validate_path_commands, validate_radii, validate_rect, validate_state_style, validate_stroke,
};
use crate::rules::{is_clean_text, is_theme_asset_name};

const DECOR_COMMON_KEYS: &[&str] = &[
    "id",
    "type",
    "opacity",
    "rotate",
    "scale",
    "scaleX",
    "scaleY",
    "translateX",
    "translateY",
    "clip",
    "shadows",
    "glows",
    "blur",
    "backdropBlur",
    "interactive",
    "when",
    "hover",
    "pressed",
    "animations",
];

pub(crate) fn check_unknown_decor_keys(raw: &Value, errors: &mut Vec<String>) {
    let Some(obj) = raw.as_object() else { return };
    for field in ["decorUnder", "decorOver"] {
        if let Some(arr) = obj.get(field).and_then(Value::as_array) {
            check_decor_array_keys(arr, field, errors);
        }
    }
    if let Some(states) = obj.get("states").and_then(Value::as_object) {
        for (st_name, st_val) in states {
            let Some(st_obj) = st_val.as_object() else {
                continue;
            };
            for field in ["decorUnder", "decorOver"] {
                if let Some(arr) = st_obj.get(field).and_then(Value::as_array) {
                    check_decor_array_keys(arr, &format!("states.{st_name}.{field}"), errors);
                }
            }
        }
    }
}

fn check_decor_array_keys(arr: &[Value], prefix: &str, errors: &mut Vec<String>) {
    for (idx, item) in arr.iter().enumerate() {
        let Some(obj) = item.as_object() else {
            continue;
        };
        let path = format!("{prefix}[{idx}]");
        let kind_keys: &[&str] = match obj.get("type").and_then(Value::as_str) {
            Some("rect") => &["rect", "fill", "border"],
            Some("rounded-rect") => &["rect", "radius", "fill", "border"],
            Some("ellipse") => &["rect", "fill", "border"],
            Some("path") => &["commands", "fill", "stroke"],
            Some("svg") => &["rect", "asset", "tint", "fit"],
            Some("image") => &["rect", "asset", "fit", "radius"],
            Some("text") => &[
                "rect",
                "text",
                "size",
                "weight",
                "italic",
                "color",
                "font",
                "align",
                "letterSpacing",
                "maxLines",
            ],
            Some("group") => &["bounds", "children"],
            _ => continue,
        };
        for key in obj.keys() {
            if !DECOR_COMMON_KEYS.contains(&key.as_str()) && !kind_keys.contains(&key.as_str()) {
                errors.push(format!("{path}: unknown field '{key}'"));
            }
        }
        if let Some(children) = obj.get("children").and_then(Value::as_array) {
            check_decor_array_keys(children, &format!("{path}.children"), errors);
        }
    }
}

pub(crate) fn validate_decor_list(
    layers: &[DecorLayer],
    pal: &BTreeMap<String, String>,
    at: &str,
    depth: usize,
    total_defined: &mut usize,
    errors: &mut Vec<String>,
) {
    let mut ids = BTreeSet::new();
    for (idx, layer) in layers.iter().enumerate() {
        let loc = format!("{at}[{idx}]");
        *total_defined += 1;
        if !is_layer_id(&layer.id) {
            errors.push(format!("{loc}.id: invalid layer id '{}'", layer.id));
        } else if !ids.insert(layer.id.as_str()) {
            errors.push(format!("{loc}.id: duplicate layer id '{}'", layer.id));
        }
        validate_decor_layer(layer, pal, &loc, depth, total_defined, errors);
    }
}

fn validate_decor_layer(
    layer: &DecorLayer,
    pal: &BTreeMap<String, String>,
    at: &str,
    depth: usize,
    total_defined: &mut usize,
    errors: &mut Vec<String>,
) {
    match &layer.kind {
        DecorKind::Rect { rect, fill, border } | DecorKind::Ellipse { rect, fill, border } => {
            validate_rect(rect, &format!("{at}.rect"), errors);
            validate_paint(fill, pal, &format!("{at}.fill"), errors);
            if let Some(b) = border {
                validate_border(b, pal, &format!("{at}.border"), errors);
            }
        }
        DecorKind::RoundedRect {
            rect,
            radius,
            fill,
            border,
        } => {
            validate_rect(rect, &format!("{at}.rect"), errors);
            validate_radii(radius, &format!("{at}.radius"), errors);
            validate_paint(fill, pal, &format!("{at}.fill"), errors);
            if let Some(b) = border {
                validate_border(b, pal, &format!("{at}.border"), errors);
            }
        }
        DecorKind::Path {
            commands,
            fill,
            stroke,
        } => {
            validate_path_commands(commands, &format!("{at}.commands"), errors);
            validate_paint(fill, pal, &format!("{at}.fill"), errors);
            if let Some(st) = stroke {
                validate_stroke(st, pal, &format!("{at}.stroke"), errors);
            }
        }
        DecorKind::Svg {
            rect, asset, tint, ..
        } => {
            validate_rect(rect, &format!("{at}.rect"), errors);
            if !is_theme_asset_name(asset) || !asset.ends_with(".svg") {
                errors.push(format!("{at}.asset: '{asset}' must be a valid .svg asset"));
            }
            if let Some(t) = tint {
                validate_color_spec(t, pal, &format!("{at}.tint"), errors);
            }
        }
        DecorKind::Image {
            rect,
            asset,
            radius,
            ..
        } => {
            validate_rect(rect, &format!("{at}.rect"), errors);
            if !is_raster_asset_name(asset) {
                errors.push(format!(
                    "{at}.asset: '{asset}' must be a valid png/jpg/jpeg/webp asset"
                ));
            }
            if let Some(r) = radius {
                validate_radii(r, &format!("{at}.radius"), errors);
            }
        }
        DecorKind::Text {
            rect,
            text,
            size,
            weight,
            color,
            letter_spacing,
            max_lines,
            ..
        } => {
            validate_rect(rect, &format!("{at}.rect"), errors);
            if !is_clean_text(text, MINI_PLAYER_MAX_TEXT_CHARS) {
                errors.push(format!(
                    "{at}.text: must be 1..={MINI_PLAYER_MAX_TEXT_CHARS} clean characters"
                ));
            }
            if !size.is_finite() || !(6.0..=64.0).contains(size) {
                errors.push(format!("{at}.size: must be within 6..=64"));
            }
            if let Some(w) = weight
                && !(100..=900).contains(w)
            {
                errors.push(format!("{at}.weight: must be within 100..=900"));
            }
            if let Some(ls) = letter_spacing
                && (!ls.is_finite() || !(-8.0..=16.0).contains(ls))
            {
                errors.push(format!("{at}.letterSpacing: must be within -8..=16"));
            }
            if let Some(ml) = max_lines
                && (*ml == 0 || *ml > 4)
            {
                errors.push(format!("{at}.maxLines: must be within 1..=4"));
            }
            validate_color_spec(color, pal, &format!("{at}.color"), errors);
        }
        DecorKind::Group { bounds, children } => {
            if depth + 1 > MINI_PLAYER_MAX_GROUP_DEPTH {
                errors.push(format!(
                    "{at}: group nesting depth exceeds limit {MINI_PLAYER_MAX_GROUP_DEPTH}"
                ));
                return;
            }
            if let Some(b) = bounds {
                validate_rect(b, &format!("{at}.bounds"), errors);
            }
            validate_decor_list(
                children,
                pal,
                &format!("{at}.children"),
                depth + 1,
                total_defined,
                errors,
            );
        }
    }

    validate_common_style(
        layer.opacity,
        layer.blur,
        layer.backdrop_blur,
        layer.rotate,
        &layer.shadows,
        &layer.glows,
        layer.clip.as_ref(),
        pal,
        at,
        errors,
    );
    for (name, val) in [
        ("scale", layer.scale),
        ("scaleX", layer.scale_x),
        ("scaleY", layer.scale_y),
    ] {
        if let Some(v) = val
            && (!v.is_finite() || !(0.0..=4.0).contains(&v))
        {
            errors.push(format!("{at}.{name}: must be within 0..=4"));
        }
    }
    for (name, val) in [
        ("translateX", layer.translate_x),
        ("translateY", layer.translate_y),
    ] {
        if let Some(v) = val
            && (!v.is_finite() || !(-480.0..=480.0).contains(&v))
        {
            errors.push(format!("{at}.{name}: out of range"));
        }
    }
    if let Some(h) = &layer.hover {
        validate_state_style(h, pal, &format!("{at}.hover"), errors);
    }
    if let Some(p) = &layer.pressed {
        validate_state_style(p, pal, &format!("{at}.pressed"), errors);
    }
    validate_animations(&layer.animations, pal, &format!("{at}.animations"), errors);
}

fn is_layer_id(id: &str) -> bool {
    let b = id.as_bytes();
    if b.is_empty() || b.len() > 48 {
        return false;
    }
    (b[0].is_ascii_lowercase() || b[0].is_ascii_digit())
        && b[1..]
            .iter()
            .all(|&c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-' || c == b'_')
}
