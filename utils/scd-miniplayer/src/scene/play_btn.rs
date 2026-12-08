use scd_native_ui::{UiIcon, WidgetCtx, icon_layer};
use scd_paint::{
    AccessibilityInfo, AccessibilityRole, Border, Color, CornerRadii, GradientStop, Layer,
    LayerKind, LayerStyle, LinearGradient, Paint, Point, Rect, Shadow, StateOverride,
};

use crate::slots::{SlotId, SlotStyleOverride};

pub(crate) struct HeroPlaySpec<'a> {
    pub rect: Rect,
    pub radius: f32,
    pub playing: bool,
    pub loading: bool,
    pub disabled: bool,
    pub dimmed_ct: bool,
    pub compact: bool,
    pub a11y_name: &'a str,
    pub style_override: &'a SlotStyleOverride,
}

pub(crate) fn push_hero_play_button(ctx: &mut WidgetCtx<'_>, spec: HeroPlaySpec<'_>) {
    let tokens = ctx.tokens;
    let radii = spec
        .style_override
        .radii
        .unwrap_or(CornerRadii::uniform(spec.radius));
    let fill = spec.style_override.fill.clone().unwrap_or_else(|| {
        if spec.dimmed_ct {
            Paint::Solid(tokens.accent.with_alpha(0.55).into())
        } else {
            Paint::LinearGradient(LinearGradient {
                start: Point::new(0.0, 0.0),
                end: Point::new(0.0, 1.0),
                stops: vec![
                    GradientStop::new(0.0, tokens.accent_hi),
                    GradientStop::new(1.0, tokens.accent),
                ],
            })
        }
    });
    let border = spec.style_override.border.clone().or_else(|| {
        let ba = if spec.dimmed_ct {
            0.14
        } else if spec.compact {
            0.20
        } else {
            0.24
        };
        Some(Border::solid(1.0, Color::WHITE.with_alpha(ba)))
    });
    let btn_alpha = if spec.dimmed_ct {
        0.58
    } else if spec.disabled {
        0.45
    } else {
        1.0
    } * spec.style_override.opacity.unwrap_or(1.0);
    let mut style = LayerStyle {
        opacity: btn_alpha,
        ..LayerStyle::default()
    };
    if !spec.disabled && !spec.dimmed_ct && !spec.compact {
        if spec.style_override.shadows.is_empty() {
            style.shadows.push(Shadow::new(
                0.0,
                5.0,
                14.0,
                -2.0,
                tokens.accent.with_alpha(0.48),
            ));
            style.shadows.push(Shadow::new(
                0.0,
                2.0,
                4.0,
                0.0,
                Color::BLACK.with_alpha(0.45),
            ));
        } else {
            style.shadows = spec.style_override.shadows.clone();
        }
    }
    let mut a11y = AccessibilityInfo::new(AccessibilityRole::Button, spec.a11y_name);
    a11y.disabled = spec.disabled;

    let id = SlotId::Play.as_str();
    let mut layer = Layer::new(
        id,
        LayerKind::RoundedRect {
            rect: spec.rect,
            radii,
            fill,
            border,
        },
    )
    .with_style(style);
    if !spec.disabled {
        layer = layer.with_interactive(a11y);
        layer.hover_style = Some(StateOverride {
            scale: Some(1.03),
            ..StateOverride::default()
        });
        layer.pressed_style = Some(StateOverride {
            scale: Some(0.96),
            ..StateOverride::default()
        });
    } else {
        layer.accessibility = Some(a11y);
    }
    ctx.scene.layers.push(layer);

    let fg = tokens.accent_contrast.with_alpha(if spec.dimmed_ct {
        0.60
    } else if spec.disabled {
        0.55
    } else {
        1.0
    });
    let icon_size = if spec.rect.height >= 34.0 { 15.0 } else { 13.0 };
    if spec.loading {
        let ring = Rect::new(
            spec.rect.x + (spec.rect.width - 14.0) * 0.5,
            spec.rect.y + (spec.rect.height - 14.0) * 0.5,
            14.0,
            14.0,
        );
        ctx.scene.layers.push(Layer::new(
            format!("{id}-load"),
            LayerKind::Ellipse {
                rect: ring,
                fill: Paint::None,
                border: Some(Border::solid(2.0, fg.with_alpha(0.75))),
            },
        ));
    } else {
        let icon = if spec.playing {
            UiIcon::Pause
        } else {
            UiIcon::Play
        };
        let nudge_x = if spec.playing { 0.0 } else { 1.0 };
        let ix = spec.rect.x + (spec.rect.width - icon_size) * 0.5 + nudge_x;
        let iy = spec.rect.y + (spec.rect.height - icon_size) * 0.5;
        ctx.scene.layers.push(icon_layer(
            format!("{id}-ic"),
            Rect::new(ix, iy, icon_size, icon_size),
            icon,
            fg,
        ));
    }

    if !spec.disabled {
        ctx.maybe_focus_ring(id, spec.rect, spec.radius);
    }
}
