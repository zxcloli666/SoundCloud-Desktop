use scd_paint::{
    AccessibilityInfo, AccessibilityRole, Border, Color, CornerRadii, GradientStop, Layer,
    LayerKind, LayerStyle, LinearGradient, Paint, Point, Rect, Shadow, StateOverride, TextAlign,
    TextLayer, TextOverflow,
};

use crate::icons::UiIcon;
use crate::widgets::{WidgetCtx, icon_layer, text_layer};

pub struct PillButtonSpec<'a> {
    pub id: &'a str,
    pub rect: Rect,
    pub label: &'a str,
    pub a11y_name: &'a str,
    pub bg: Option<Color>,
    pub fg: Option<Color>,
    pub border: Option<Color>,
    pub font_size: f32,
}

pub struct IconButtonSpec<'a> {
    pub id: &'a str,
    pub rect: Rect,
    pub icon: UiIcon,
    pub icon_size: f32,
    pub a11y_name: &'a str,
    pub active: bool,
    pub toggle: Option<bool>,
    pub tint_override: Option<Color>,
}

pub struct RoundPlaySpec<'a> {
    pub id: &'a str,
    pub rect: Rect,
    pub playing: bool,
    pub a11y_name: &'a str,
}

pub struct XsButtonSpec<'a> {
    pub id: &'a str,
    pub rect: Rect,
    pub icon: UiIcon,
    pub a11y_name: &'a str,
    pub tint_override: Option<Color>,
}

pub fn pill_button(ctx: &mut WidgetCtx<'_>, spec: PillButtonSpec<'_>) {
    let tokens = ctx.tokens;
    let radius = spec.rect.height * 0.5;
    let bg = spec.bg.unwrap_or(tokens.pill_bg);
    let fg = spec.fg.unwrap_or(tokens.text);
    let border = spec
        .border
        .or(tokens.pill_border)
        .map(|c| Border::solid(1.0, c));
    let mut layer = Layer::new(
        spec.id,
        LayerKind::RoundedRect {
            rect: spec.rect,
            radii: CornerRadii::uniform(radius),
            fill: Paint::Solid(bg.into()),
            border,
        },
    )
    .with_interactive(AccessibilityInfo::new(
        AccessibilityRole::Button,
        spec.a11y_name,
    ));
    layer.hover_style = Some(StateOverride {
        fill: Some(Paint::Solid(tokens.pill_hover.into())),
        ..StateOverride::default()
    });
    layer.pressed_style = Some(StateOverride {
        fill: Some(Paint::Solid(tokens.pill_pressed.into())),
        scale: Some(0.97),
        ..StateOverride::default()
    });
    ctx.scene.layers.push(layer);
    ctx.scene.layers.push(text_layer(
        format!("{}-label", spec.id),
        spec.label,
        spec.rect,
        spec.font_size,
        tokens.weights.pill,
        fg,
        TextAlign::Center,
        tokens,
    ));
    ctx.maybe_focus_ring(spec.id, spec.rect, radius);
}

pub fn icon_button(ctx: &mut WidgetCtx<'_>, spec: IconButtonSpec<'_>) {
    let tokens = ctx.tokens;
    let radius = tokens.radii.button;
    let mut a11y = AccessibilityInfo::new(
        if spec.toggle.is_some() {
            AccessibilityRole::Toggle
        } else {
            AccessibilityRole::Button
        },
        spec.a11y_name,
    );
    a11y.checked = spec.toggle;
    let mut bg = Layer::new(
        spec.id,
        LayerKind::RoundedRect {
            rect: spec.rect,
            radii: CornerRadii::uniform(radius),
            fill: Paint::None,
            border: None,
        },
    )
    .with_interactive(a11y);
    bg.hover_style = Some(StateOverride {
        fill: Some(Paint::Solid(tokens.row_hover.into())),
        ..StateOverride::default()
    });
    bg.pressed_style = Some(StateOverride {
        fill: Some(Paint::Solid(tokens.row_pressed.into())),
        scale: Some(0.94),
        ..StateOverride::default()
    });
    ctx.scene.layers.push(bg);

    let tint = spec.tint_override.unwrap_or(if spec.active {
        tokens.accent
    } else {
        tokens.muted
    });
    let ix = spec.rect.x + (spec.rect.width - spec.icon_size) * 0.5;
    let iy = spec.rect.y + (spec.rect.height - spec.icon_size) * 0.5;
    ctx.scene.layers.push(icon_layer(
        format!("{}-ic", spec.id),
        Rect::new(ix, iy, spec.icon_size, spec.icon_size),
        spec.icon,
        tint,
    ));
    ctx.maybe_focus_ring(spec.id, spec.rect, radius);
}

pub fn round_play_button(ctx: &mut WidgetCtx<'_>, spec: RoundPlaySpec<'_>) {
    let tokens = ctx.tokens;
    let radius = spec.rect.width * 0.5;
    let fill = if tokens.play_bg_top == tokens.play_bg_bot {
        Paint::Solid(tokens.play_bg_top.into())
    } else {
        Paint::LinearGradient(LinearGradient {
            start: Point::new(0.0, 0.0),
            end: Point::new(0.0, 1.0),
            stops: vec![
                GradientStop::new(0.0, tokens.play_bg_top),
                GradientStop::new(1.0, tokens.play_bg_bot),
            ],
        })
    };
    let mut style = LayerStyle::default();
    if let Some(shadow) = tokens.play_shadow {
        style.shadows.push(Shadow::new(0.0, 3.0, 6.0, -1.0, shadow));
    }
    let mut bg = Layer::new(
        spec.id,
        LayerKind::RoundedRect {
            rect: spec.rect,
            radii: CornerRadii::uniform(radius),
            fill,
            border: None,
        },
    )
    .with_style(style)
    .with_interactive(AccessibilityInfo::new(
        AccessibilityRole::Button,
        spec.a11y_name,
    ));
    bg.hover_style = Some(StateOverride {
        scale: Some(1.04),
        ..StateOverride::default()
    });
    bg.pressed_style = Some(StateOverride {
        scale: Some(0.95),
        ..StateOverride::default()
    });
    ctx.scene.layers.push(bg);

    let icon_size = 13.0;
    let icon = if spec.playing {
        UiIcon::Pause
    } else {
        UiIcon::Play
    };
    let nudge_x = if spec.playing { 0.0 } else { 0.8 };
    let ix = spec.rect.x + (spec.rect.width - icon_size) * 0.5 + nudge_x;
    let iy = spec.rect.y + (spec.rect.height - icon_size) * 0.5;
    ctx.scene.layers.push(icon_layer(
        format!("{}-ic", spec.id),
        Rect::new(ix, iy, icon_size, icon_size),
        icon,
        tokens.play_fg,
    ));
    ctx.maybe_focus_ring(spec.id, spec.rect, radius);
}

pub fn xs_icon_button(ctx: &mut WidgetCtx<'_>, spec: XsButtonSpec<'_>) {
    let tokens = ctx.tokens;
    let radius = spec.rect.width * 0.5;
    let mut bg = Layer::new(
        spec.id,
        LayerKind::RoundedRect {
            rect: spec.rect,
            radii: CornerRadii::uniform(radius),
            fill: Paint::Solid(tokens.xs_close_bg.into()),
            border: None,
        },
    )
    .with_interactive(AccessibilityInfo::new(
        AccessibilityRole::Button,
        spec.a11y_name,
    ));
    bg.hover_style = Some(StateOverride {
        fill: Some(Paint::Solid(tokens.xs_close_hover.into())),
        ..StateOverride::default()
    });
    bg.pressed_style = Some(StateOverride {
        scale: Some(0.92),
        ..StateOverride::default()
    });
    ctx.scene.layers.push(bg);

    let size = 9.0;
    let ix = spec.rect.x + (spec.rect.width - size) * 0.5;
    let iy = spec.rect.y + (spec.rect.height - size) * 0.5;
    ctx.scene.layers.push(icon_layer(
        format!("{}-ic", spec.id),
        Rect::new(ix, iy, size, size),
        spec.icon,
        spec.tint_override.unwrap_or(tokens.muted),
    ));
    ctx.maybe_focus_ring(spec.id, spec.rect, radius);
}

pub fn badge(
    ctx: &mut WidgetCtx<'_>,
    id: &str,
    rect: Rect,
    label: &str,
    fg: Option<Color>,
    bg: Option<Color>,
) {
    let tokens = ctx.tokens;
    ctx.scene.layers.push(Layer::new(
        id,
        LayerKind::RoundedRect {
            rect,
            radii: CornerRadii::uniform(tokens.radii.badge),
            fill: Paint::Solid(bg.unwrap_or(tokens.badge_bg).into()),
            border: None,
        },
    ));
    let mut t = TextLayer::new(label, rect, 9.5, fg.unwrap_or(tokens.badge_fg));
    t.font = tokens.font.clone();
    t.weight = tokens.weights.bold;
    t.letter_spacing = 0.38;
    t.align = TextAlign::Center;
    t.line_height = Some(rect.height);
    t.max_lines = Some(1);
    t.overflow = TextOverflow::Clip;
    ctx.scene
        .layers
        .push(Layer::new(format!("{id}-txt"), LayerKind::Text(t)));
}
