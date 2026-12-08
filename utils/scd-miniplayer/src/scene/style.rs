use scd_native_ui::{UiIcon, WidgetCtx, icon_layer};
use scd_paint::{
    AccessibilityInfo, AccessibilityRole, Border, Color, CornerRadii, FontFamily, FontWeight,
    GradientStop, Layer, LayerId, LayerKind, LayerStyle, LinearGradient, Paint, Point, Rect,
    Shadow, StateOverride, TextAlign, TextLayer, TextOverflow,
};

use crate::scene::colors::DeckColors;
use crate::slots::{SlotId, SlotStyleOverride};

pub(crate) struct KeyBtnSpec<'a> {
    pub id: SlotId,
    pub rect: Rect,
    pub radius: f32,
    pub icon: UiIcon,
    pub icon_size: f32,
    pub a11y_name: &'a str,
    pub active: bool,
    pub danger: bool,
    pub led: bool,
    pub disabled: bool,
    pub opacity: f32,
    pub style_override: &'a SlotStyleOverride,
}

pub(crate) fn push_key_button(ctx: &mut WidgetCtx<'_>, dc: &DeckColors, spec: KeyBtnSpec<'_>) {
    let radii = spec
        .style_override
        .radii
        .unwrap_or(CornerRadii::uniform(spec.radius));
    let (fill, border_color, fg) = if spec.danger {
        (
            Paint::Solid(dc.danger_bg.into()),
            dc.danger_border,
            dc.danger_fg,
        )
    } else if spec.active {
        (
            Paint::Solid(dc.active_bg.into()),
            dc.active_border,
            dc.active_fg,
        )
    } else {
        (
            Paint::LinearGradient(LinearGradient {
                start: Point::new(0.0, 0.0),
                end: Point::new(0.0, 1.0),
                stops: vec![
                    GradientStop::new(0.0, dc.key_top),
                    GradientStop::new(1.0, dc.key_bot),
                ],
            }),
            dc.key_border,
            dc.key_fg,
        )
    };
    let final_fill = spec.style_override.fill.clone().unwrap_or(fill);
    let final_border = spec
        .style_override
        .border
        .clone()
        .or_else(|| Some(Border::solid(1.0, border_color)));
    let alpha = spec.opacity * spec.style_override.opacity.unwrap_or(1.0);
    let eff_alpha = if spec.disabled { alpha * 0.42 } else { alpha };

    let mut style = LayerStyle {
        opacity: eff_alpha,
        shadows: if spec.style_override.shadows.is_empty() && !spec.active && !spec.danger {
            vec![Shadow::new(0.0, 1.0, 2.0, 0.0, dc.key_shadow)]
        } else {
            spec.style_override.shadows.clone()
        },
        glows: spec.style_override.glows.clone(),
        ..LayerStyle::default()
    };
    if spec.disabled {
        style.shadows.clear();
    }

    let mut a11y = AccessibilityInfo::new(
        if spec.led {
            AccessibilityRole::Toggle
        } else {
            AccessibilityRole::Button
        },
        spec.a11y_name,
    );
    a11y.disabled = spec.disabled;
    if spec.led {
        a11y.checked = Some(spec.active || spec.danger);
    }

    let id_str = spec.id.as_str();
    let mut layer = Layer::new(
        id_str,
        LayerKind::RoundedRect {
            rect: spec.rect,
            radii,
            fill: final_fill,
            border: final_border,
        },
    )
    .with_style(style);
    if !spec.disabled {
        layer = layer.with_interactive(a11y);
        layer.hover_style = Some(StateOverride {
            fill: Some(Paint::Solid(
                if spec.active {
                    dc.active_bg.with_alpha(0.24)
                } else {
                    dc.key_hover
                }
                .into(),
            )),
            ..StateOverride::default()
        });
        layer.pressed_style = Some(StateOverride {
            fill: Some(Paint::Solid(dc.key_pressed.into())),
            scale: Some(0.95),
            ..StateOverride::default()
        });
    } else {
        layer.accessibility = Some(a11y);
    }
    ctx.scene.layers.push(layer);

    let icon_tint = if spec.disabled {
        fg.with_alpha(0.42 * alpha)
    } else {
        fg.with_alpha(alpha)
    };
    let ix = spec.rect.x + (spec.rect.width - spec.icon_size) * 0.5;
    let iy = spec.rect.y + (spec.rect.height - spec.icon_size) * 0.5
        - if spec.led && (spec.active || spec.danger) {
            1.0
        } else {
            0.0
        };
    ctx.scene.layers.push(icon_layer(
        format!("{id_str}-ic"),
        Rect::new(ix, iy, spec.icon_size, spec.icon_size),
        spec.icon,
        icon_tint,
    ));

    if spec.led && (spec.active || spec.danger) {
        let lx = spec.rect.x + (spec.rect.width - 4.0) * 0.5;
        let ly = spec.rect.bottom() - 5.0;
        ctx.scene.layers.push(Layer::new(
            format!("{id_str}-led"),
            LayerKind::RoundedRect {
                rect: Rect::new(lx, ly, 4.0, 2.0),
                radii: CornerRadii::uniform(1.0),
                fill: Paint::Solid(icon_tint.into()),
                border: None,
            },
        ));
    }

    if !spec.disabled {
        ctx.maybe_focus_ring(id_str, spec.rect, spec.radius);
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn mono_text(
    id: impl Into<LayerId>,
    text: impl Into<String>,
    rect: Rect,
    size: f32,
    weight: FontWeight,
    color: Color,
    align: TextAlign,
    letter_spacing: f32,
) -> Layer {
    let mut t = TextLayer::new(text, rect, size, color);
    t.font = FontFamily::Monospace;
    t.weight = weight;
    t.letter_spacing = letter_spacing;
    t.align = align;
    t.line_height = Some(rect.height.max(size));
    t.max_lines = Some(1);
    t.overflow = TextOverflow::Clip;
    Layer::new(id, LayerKind::Text(t))
}
