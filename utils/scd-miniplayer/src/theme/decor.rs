use std::collections::HashSet;

use scd_native_ui::ThemeTokens;
use scd_paint::{
    ClipShape, FontFamily, FontWeight, Layer, LayerKind, LayerStyle, Palette, TextAlign, TextLayer,
    TextOverflow, Transform2D,
};
use scd_themes::mini_player::{
    DecorKind, DecorLayer, FontFamilySpec, LayerCondition, TextAlignSpec,
};

use crate::model::{MiniPlayerMode, MiniPlayerModel};
use crate::slots::{DecorLayerSpec, LayoutVariant};
use crate::theme::anim::compile_animations;
use crate::theme::color::{
    to_border, to_clip, to_color_ref, to_glows, to_image_fit, to_paint, to_path, to_radii, to_rect,
    to_shadows, to_stroke,
};
use crate::theme::slots_apply::to_state_override;

pub(crate) fn condition_matches(cond: Option<LayerCondition>, model: &MiniPlayerModel) -> bool {
    let Some(c) = cond else {
        return true;
    };
    let variant = model.layout_variant();
    let playing = model.logged_in && model.track.as_ref().is_some_and(|t| t.playing);
    match c {
        LayerCondition::Normal => model.mode == MiniPlayerMode::Normal,
        LayerCondition::Game => model.mode == MiniPlayerMode::Game,
        LayerCondition::GameCompact => variant == LayoutVariant::GameCompact,
        LayerCondition::GameFull => variant == LayoutVariant::GameFull,
        LayerCondition::Playing => playing,
        LayerCondition::Paused => !playing,
        LayerCondition::ClickThrough => model.click_through,
        LayerCondition::NotClickThrough => !model.click_through,
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn compile_decor_list(
    layers: &[DecorLayer],
    hidden: &HashSet<&str>,
    pal: &Palette,
    tokens: &ThemeTokens,
    chassis_clip: &ClipShape,
    offset: (f32, f32),
    asset_prefix: &str,
    model: &MiniPlayerModel,
) -> Vec<DecorLayerSpec> {
    layers
        .iter()
        .filter_map(|d| {
            compile_decor(
                d,
                hidden,
                pal,
                tokens,
                chassis_clip,
                offset,
                asset_prefix,
                model,
            )
        })
        .map(|layer| DecorLayerSpec {
            id: layer.id.as_str().to_owned(),
            layer,
        })
        .collect()
}

#[allow(clippy::too_many_arguments)]
fn compile_decor(
    d: &DecorLayer,
    hidden: &HashSet<&str>,
    pal: &Palette,
    tokens: &ThemeTokens,
    chassis_clip: &ClipShape,
    (dx, dy): (f32, f32),
    asset_prefix: &str,
    model: &MiniPlayerModel,
) -> Option<Layer> {
    if hidden.contains(d.id.as_str()) || !condition_matches(d.when, model) {
        return None;
    }
    let kind = match &d.kind {
        DecorKind::Rect { rect, fill, border } => LayerKind::Rect {
            rect: to_rect(*rect, dx, dy),
            fill: to_paint(fill, pal, asset_prefix),
            border: border.as_ref().map(|b| to_border(b, pal, asset_prefix)),
        },
        DecorKind::RoundedRect {
            rect,
            radius,
            fill,
            border,
        } => LayerKind::RoundedRect {
            rect: to_rect(*rect, dx, dy),
            radii: to_radii(radius),
            fill: to_paint(fill, pal, asset_prefix),
            border: border.as_ref().map(|b| to_border(b, pal, asset_prefix)),
        },
        DecorKind::Ellipse { rect, fill, border } => LayerKind::Ellipse {
            rect: to_rect(*rect, dx, dy),
            fill: to_paint(fill, pal, asset_prefix),
            border: border.as_ref().map(|b| to_border(b, pal, asset_prefix)),
        },
        DecorKind::Path {
            commands,
            fill,
            stroke,
        } => LayerKind::Path {
            path: to_path(commands, dx, dy),
            fill: to_paint(fill, pal, asset_prefix),
            stroke: stroke.as_ref().map(|s| to_stroke(s, pal, asset_prefix)),
        },
        DecorKind::Image {
            rect,
            asset,
            fit,
            radius,
        } => LayerKind::Image {
            rect: to_rect(*rect, dx, dy),
            key: format!("{asset_prefix}{asset}"),
            fit: to_image_fit(*fit),
            radii: radius
                .as_ref()
                .map_or(scd_paint::CornerRadii::ZERO, to_radii),
        },
        DecorKind::Svg {
            rect,
            asset,
            tint,
            fit,
        } => LayerKind::Svg {
            rect: to_rect(*rect, dx, dy),
            key: format!("{asset_prefix}{asset}"),
            tint: tint.as_deref().map(|c| to_color_ref(c, pal)),
            fit: to_image_fit(*fit),
        },
        DecorKind::Text {
            rect,
            text,
            size,
            weight,
            italic,
            color,
            font,
            align,
            letter_spacing,
            max_lines,
        } => {
            let mut tl = TextLayer::new(
                text.clone(),
                to_rect(*rect, dx, dy),
                *size,
                to_color_ref(color, pal),
            );
            tl.weight = FontWeight(weight.unwrap_or(500));
            tl.italic = italic.unwrap_or(false);
            tl.font = match font {
                FontFamilySpec::Theme => tokens.font.clone(),
                FontFamilySpec::SansSerif => FontFamily::SansSerif,
                FontFamilySpec::Serif => FontFamily::Serif,
                FontFamilySpec::Monospace => FontFamily::Monospace,
            };
            tl.align = match align {
                TextAlignSpec::Left => TextAlign::Left,
                TextAlignSpec::Center => TextAlign::Center,
                TextAlignSpec::Right => TextAlign::Right,
            };
            tl.letter_spacing = letter_spacing.unwrap_or(0.0);
            tl.line_height = Some(rect.height.max(*size));
            tl.max_lines = max_lines.or(Some(1));
            tl.overflow = TextOverflow::Ellipsis;
            LayerKind::Text(tl)
        }
        DecorKind::Group { bounds, children } => {
            let compiled = children
                .iter()
                .filter_map(|c| {
                    compile_decor(
                        c,
                        hidden,
                        pal,
                        tokens,
                        chassis_clip,
                        (dx, dy),
                        asset_prefix,
                        model,
                    )
                })
                .collect();
            LayerKind::Group {
                bounds: bounds.map(|b| to_rect(b, dx, dy)),
                children: compiled,
            }
        }
    };

    let light = model.perf_mode == scd_settings::PerfMode::Light;
    let uniform_scale = d.scale.unwrap_or(1.0);
    let mut style = LayerStyle {
        opacity: d.opacity.unwrap_or(1.0),
        transform: Transform2D {
            translate_x: d.translate_x.unwrap_or(0.0),
            translate_y: d.translate_y.unwrap_or(0.0),
            scale_x: d.scale_x.unwrap_or(uniform_scale),
            scale_y: d.scale_y.unwrap_or(uniform_scale),
            rotate_deg: d.rotate.unwrap_or(0.0),
            origin: None,
        },
        clip: d.clip.as_ref().map(|c| to_clip(c, chassis_clip, dx, dy)),
        shadows: if light {
            Vec::new()
        } else {
            to_shadows(&d.shadows, pal)
        },
        glows: if light {
            Vec::new()
        } else {
            to_glows(&d.glows, pal)
        },
        blur: if light { 0.0 } else { d.blur.unwrap_or(0.0) },
        backdrop_blur: if light {
            0.0
        } else {
            d.backdrop_blur.unwrap_or(0.0)
        },
        visible: true,
    };
    if model.click_through {
        style.opacity *= 0.72;
    }

    let mut layer = Layer::new(format!("theme-decor-{}", d.id), kind).with_style(style);
    layer.interactive = d.interactive.unwrap_or(false) && !model.click_through;
    layer.hover_style = d
        .hover
        .as_ref()
        .map(|h| to_state_override(h, pal, asset_prefix));
    layer.pressed_style = d
        .pressed
        .as_ref()
        .map(|p| to_state_override(p, pal, asset_prefix));
    layer.animations = compile_animations(&d.animations, pal, model.animations_allowed());
    Some(layer)
}
