use scd_native_ui::{UiIcon, WidgetCtx, icon_layer};
use scd_paint::{
    AccessibilityInfo, AccessibilityRole, Border, Color, CornerRadii, FontWeight, Layer, LayerKind,
    Paint, Rect, StateOverride, TextAlign,
};

use crate::scene::colors::DeckColors;
use crate::scene::style::mono_text;
use crate::slots::SlotId;

#[derive(Clone, Copy)]
pub(crate) enum WinBtnTone {
    Ghost,
    Highlighted,
    Active,
}

pub(crate) fn push_grip(ctx: &mut WidgetCtx<'_>, rect: Rect, dc: &DeckColors) {
    let cy = rect.y + (rect.height - 3.0) * 0.5;
    let start_x = rect.x + (rect.width - 15.0) * 0.5;
    for idx in 0..3 {
        let dx = start_x + idx as f32 * 6.0;
        ctx.scene.layers.push(Layer::new(
            format!("grip-dot-{idx}"),
            LayerKind::Ellipse {
                rect: Rect::new(dx, cy, 3.0, 3.0),
                fill: Paint::Solid(dc.grip_dot.into()),
                border: None,
            },
        ));
    }
}

pub(crate) fn push_chip(
    ctx: &mut WidgetCtx<'_>,
    id: &str,
    rect: Rect,
    label: &str,
    fg: Color,
    bg: Color,
    border: Color,
) {
    ctx.scene.layers.push(Layer::new(
        id,
        LayerKind::RoundedRect {
            rect,
            radii: CornerRadii::uniform(4.0),
            fill: Paint::Solid(bg.into()),
            border: Some(Border::solid(1.0, border)),
        },
    ));
    ctx.scene.layers.push(mono_text(
        format!("{id}-txt"),
        label,
        rect,
        9.0,
        FontWeight::BOLD,
        fg,
        TextAlign::Center,
        0.54,
    ));
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn push_win_btn(
    ctx: &mut WidgetCtx<'_>,
    dc: &DeckColors,
    id: SlotId,
    rect: Rect,
    radius: f32,
    icon: UiIcon,
    icon_size: f32,
    a11y_name: &str,
    tone: WinBtnTone,
) {
    let (fill, border, fg) = match tone {
        WinBtnTone::Ghost => (Paint::None, None, ctx.tokens.ink.with_alpha(0.56)),
        WinBtnTone::Highlighted => (
            Paint::Solid(ctx.tokens.ink.with_alpha(0.06).into()),
            Some(Border::solid(1.0, ctx.tokens.ink.with_alpha(0.10))),
            ctx.tokens.ink.with_alpha(0.78),
        ),
        WinBtnTone::Active => (
            Paint::Solid(ctx.tokens.accent.with_alpha(0.18).into()),
            Some(Border::solid(1.0, ctx.tokens.accent.with_alpha(0.42))),
            dc.active_fg,
        ),
    };
    let mut layer = Layer::new(
        id.as_str(),
        LayerKind::RoundedRect {
            rect,
            radii: CornerRadii::uniform(radius),
            fill,
            border,
        },
    )
    .with_interactive(AccessibilityInfo::new(AccessibilityRole::Button, a11y_name));
    layer.hover_style = Some(StateOverride {
        fill: Some(Paint::Solid(dc.key_hover.into())),
        ..StateOverride::default()
    });
    layer.pressed_style = Some(StateOverride {
        fill: Some(Paint::Solid(dc.key_pressed.into())),
        scale: Some(0.94),
        ..StateOverride::default()
    });
    ctx.scene.layers.push(layer);

    let ix = rect.x + (rect.width - icon_size) * 0.5;
    let iy = rect.y + (rect.height - icon_size) * 0.5;
    ctx.scene.layers.push(icon_layer(
        format!("{}-ic", id.as_str()),
        Rect::new(ix, iy, icon_size, icon_size),
        icon,
        fg,
    ));
    ctx.maybe_focus_ring(id.as_str(), rect, radius);
}

pub(crate) fn chip_width(label: &str) -> f32 {
    (label.chars().count() as f32 * 6.0 + 12.0).clamp(24.0, 74.0)
}
