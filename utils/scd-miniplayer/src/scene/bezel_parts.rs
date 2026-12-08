use scd_native_ui::{UiIcon, WidgetCtx, icon_layer};
use scd_paint::{
    AccessibilityInfo, AccessibilityRole, Border, Color, CornerRadii, FontWeight, Layer, LayerKind,
    LayerStyle, Paint, Palette, Rect, StateOverride, TextAlign,
};

use crate::scene::colors::DeckColors;
use crate::scene::style::mono_text;
use crate::slot_style::resolve_color_ref_or;
use crate::slots::{SlotId, SlotStyleOverride};

#[derive(Clone, Copy)]
pub(crate) enum WinBtnTone {
    Ghost,
    Highlighted,
    Active,
}

pub(crate) fn push_grip(
    ctx: &mut WidgetCtx<'_>,
    rect: Rect,
    ov: &SlotStyleOverride,
    dc: &DeckColors,
    pal: &Palette,
) {
    let dot_color = resolve_color_ref_or(ov.fg.as_ref(), pal, dc.grip_dot);
    let cy = rect.y + (rect.height - 3.0) * 0.5;
    let start_x = rect.x + (rect.width - 15.0) * 0.5;
    for idx in 0..3 {
        let dx = start_x + idx as f32 * 6.0;
        ctx.scene.layers.push(Layer::new(
            format!("grip-dot-{idx}"),
            LayerKind::Ellipse {
                rect: Rect::new(dx, cy, 3.0, 3.0),
                fill: Paint::Solid(dot_color.into()),
                border: None,
            },
        ));
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn push_chip(
    ctx: &mut WidgetCtx<'_>,
    id: &str,
    rect: Rect,
    label: &str,
    fg: Color,
    bg: Color,
    border: Color,
    ov: Option<&SlotStyleOverride>,
    pal: &Palette,
) {
    let radii = ov
        .and_then(|s| s.radii)
        .unwrap_or(CornerRadii::uniform(4.0));
    let fill = ov
        .and_then(|s| s.fill.clone())
        .unwrap_or_else(|| Paint::Solid(bg.into()));
    let bdr = ov
        .and_then(|s| s.border.clone())
        .or_else(|| Some(Border::solid(1.0, border)));
    let text_fg = resolve_color_ref_or(ov.and_then(|s| s.fg.as_ref()), pal, fg);
    ctx.scene.layers.push(Layer::new(
        id,
        LayerKind::RoundedRect {
            rect,
            radii,
            fill,
            border: bdr,
        },
    ));
    ctx.scene.layers.push(mono_text(
        format!("{id}-txt"),
        label,
        rect,
        ov.and_then(|s| s.font_size).unwrap_or(9.0),
        FontWeight(ov.and_then(|s| s.font_weight).unwrap_or(700)),
        text_fg,
        TextAlign::Center,
        ov.and_then(|s| s.letter_spacing).unwrap_or(0.54),
    ));
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn push_win_btn(
    ctx: &mut WidgetCtx<'_>,
    dc: &DeckColors,
    pal: &Palette,
    id: SlotId,
    rect: Rect,
    radius: f32,
    icon: UiIcon,
    icon_size: f32,
    a11y_name: &str,
    tone: WinBtnTone,
    ov: &SlotStyleOverride,
) {
    let (def_fill, def_border, def_fg) = match tone {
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
    let is_active = matches!(tone, WinBtnTone::Active);
    let fill = if is_active {
        ov.active_fill
            .clone()
            .or_else(|| ov.fill.clone())
            .unwrap_or(def_fill)
    } else {
        ov.fill.clone().unwrap_or(def_fill)
    };
    let border = if is_active {
        ov.active_border
            .clone()
            .or_else(|| ov.border.clone())
            .or(def_border)
    } else {
        ov.border.clone().or(def_border)
    };
    let fg = if is_active {
        resolve_color_ref_or(ov.active_fg.as_ref().or(ov.fg.as_ref()), pal, def_fg)
    } else {
        resolve_color_ref_or(ov.fg.as_ref(), pal, def_fg)
    };
    let radii = ov.radii.unwrap_or(CornerRadii::uniform(radius));
    let mut layer = Layer::new(
        id.as_str(),
        LayerKind::RoundedRect {
            rect,
            radii,
            fill,
            border,
        },
    )
    .with_style(LayerStyle {
        opacity: ov.opacity.unwrap_or(1.0),
        shadows: ov.shadows.clone(),
        glows: ov.glows.clone(),
        ..LayerStyle::default()
    })
    .with_interactive(AccessibilityInfo::new(AccessibilityRole::Button, a11y_name));
    layer.hover_style = Some(ov.hover.clone().unwrap_or_else(|| StateOverride {
        fill: Some(Paint::Solid(dc.key_hover.into())),
        ..StateOverride::default()
    }));
    layer.pressed_style = Some(ov.pressed.clone().unwrap_or_else(|| StateOverride {
        fill: Some(Paint::Solid(dc.key_pressed.into())),
        scale: Some(0.94),
        ..StateOverride::default()
    }));
    ctx.scene.layers.push(layer);

    let ix = rect.x + (rect.width - icon_size) * 0.5;
    let iy = rect.y + (rect.height - icon_size) * 0.5;
    ctx.scene.layers.push(icon_layer(
        format!("{}-ic", id.as_str()),
        Rect::new(ix, iy, icon_size, icon_size),
        icon,
        fg,
    ));
    ctx.maybe_focus_ring(id.as_str(), rect, radii.top_left);
}

pub(crate) fn chip_width(label: &str) -> f32 {
    (label.chars().count() as f32 * 6.0 + 12.0).clamp(24.0, 74.0)
}
