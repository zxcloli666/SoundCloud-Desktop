use std::time::Duration;

use crate::anim::{AnimProperty, KeyframeValue};
use crate::color::{ColorRef, Paint};
use crate::scene::{InteractionState, Layer};
use crate::style::{Border, Glow, StateOverride};

pub(crate) struct ResolvedStyle {
    pub opacity: f32,
    pub blur: f32,
    pub backdrop_blur: f32,
    pub fill_override: Option<Paint>,
    pub border_override: Option<Border>,
    pub border_width_override: Option<f32>,
    pub glows: Vec<Glow>,
    pub text_color_override: Option<ColorRef>,
    pub svg_tint_override: Option<ColorRef>,
}

pub(crate) fn resolve_style(
    layer: &Layer,
    now: Duration,
    state: &InteractionState,
) -> ResolvedStyle {
    let mut res = ResolvedStyle {
        opacity: layer.style.opacity,
        blur: layer.style.blur,
        backdrop_blur: layer.style.backdrop_blur,
        fill_override: None,
        border_override: None,
        border_width_override: None,
        glows: layer.style.glows.clone(),
        text_color_override: None,
        svg_tint_override: None,
    };
    for anim in &layer.animations {
        match (anim.property, anim.sample(now)) {
            (AnimProperty::Opacity, Some(KeyframeValue::Float(v))) => res.opacity = v,
            (AnimProperty::Blur, Some(KeyframeValue::Float(v))) => res.blur = v.max(0.0),
            (AnimProperty::BackdropBlur, Some(KeyframeValue::Float(v))) => {
                res.backdrop_blur = v.max(0.0);
            }
            (AnimProperty::FillColor, Some(KeyframeValue::Color(c))) => {
                res.fill_override = Some(Paint::Solid(ColorRef::Solid(c)));
            }
            (AnimProperty::BorderWidth, Some(KeyframeValue::Float(v))) => {
                res.border_width_override = Some(v.max(0.0));
            }
            (AnimProperty::GlowRadius, Some(KeyframeValue::Float(v))) => {
                for g in &mut res.glows {
                    g.radius = v.max(0.0);
                }
            }
            _ => {}
        }
    }
    let apply = |ov: &StateOverride, r: &mut ResolvedStyle| {
        if let Some(op) = ov.opacity {
            r.opacity = op;
        }
        if let Some(f) = &ov.fill {
            r.fill_override = Some(f.clone());
        }
        if let Some(b) = &ov.border {
            r.border_override = Some(b.clone());
        }
        if let Some(g) = &ov.glow {
            r.glows.push(g.clone());
        }
        if let Some(tc) = &ov.text_color {
            r.text_color_override = Some(tc.clone());
        }
        if let Some(st) = &ov.svg_tint {
            r.svg_tint_override = Some(st.clone());
        }
    };
    if state.hovered.as_ref() == Some(&layer.id)
        && let Some(ov) = &layer.hover_style
    {
        apply(ov, &mut res);
    }
    if state.pressed.as_ref() == Some(&layer.id)
        && let Some(ov) = &layer.pressed_style
    {
        apply(ov, &mut res);
    }
    res
}

pub(crate) fn resolve_transform(
    layer: &Layer,
    now: Duration,
    state: &InteractionState,
) -> crate::geom::Transform2D {
    let mut tf = layer.style.transform;
    for anim in &layer.animations {
        if let Some(KeyframeValue::Float(v)) = anim.sample(now) {
            match anim.property {
                AnimProperty::TranslateX => tf.translate_x = v,
                AnimProperty::TranslateY => tf.translate_y = v,
                AnimProperty::ScaleX => tf.scale_x = v,
                AnimProperty::ScaleY => tf.scale_y = v,
                AnimProperty::RotateDeg => tf.rotate_deg = v,
                _ => {}
            }
        }
    }
    let apply = |ov: &StateOverride, t: &mut crate::geom::Transform2D| {
        if let Some(s) = ov.scale {
            t.scale_x *= s;
            t.scale_y *= s;
        }
        if let Some(dx) = ov.translate_x {
            t.translate_x += dx;
        }
        if let Some(dy) = ov.translate_y {
            t.translate_y += dy;
        }
    };
    if state.hovered.as_ref() == Some(&layer.id)
        && let Some(ov) = &layer.hover_style
    {
        apply(ov, &mut tf);
    }
    if state.pressed.as_ref() == Some(&layer.id)
        && let Some(ov) = &layer.pressed_style
    {
        apply(ov, &mut tf);
    }
    tf
}
