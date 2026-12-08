use scd_paint::{
    AccessibilityInfo, AccessibilityRole, Color, CornerRadii, Layer, LayerKind, Paint, Rect,
    StateOverride, TextAlign,
};

use crate::icons::UiIcon;
use crate::widgets::{WidgetCtx, XsButtonSpec, icon_layer, text_layer, xs_icon_button};

pub struct MenuRowSpec<'a> {
    pub id: &'a str,
    pub rect: Rect,
    pub icon: Option<UiIcon>,
    pub icon_tint: Option<Color>,
    pub label: &'a str,
    pub value: Option<&'a str>,
    pub dot: Option<Color>,
    pub checked: Option<bool>,
    pub force_hover: bool,
    pub a11y_name: &'a str,
}

pub struct ChipRowSpec<'a> {
    pub id: &'a str,
    pub rect: Rect,
    pub icon: UiIcon,
    pub icon_tint: Option<Color>,
    pub live_dot: Option<Color>,
    pub label: &'a str,
    pub value: Option<&'a str>,
    pub clickable: bool,
    pub a11y_name: &'a str,
    pub action: Option<ChipAction<'a>>,
}

pub enum ChipAction<'a> {
    Close { id: &'a str, a11y_name: &'a str },
}

pub fn menu_row(ctx: &mut WidgetCtx<'_>, spec: MenuRowSpec<'_>) {
    let tokens = ctx.tokens;
    let radius = tokens.radii.row;
    let fill = if spec.force_hover {
        Paint::Solid(tokens.row_hover.into())
    } else {
        Paint::None
    };
    let mut a11y = AccessibilityInfo::new(AccessibilityRole::MenuItem, spec.a11y_name);
    a11y.checked = spec.checked;
    let mut bg = Layer::new(
        spec.id,
        LayerKind::RoundedRect {
            rect: spec.rect,
            radii: CornerRadii::uniform(radius),
            fill,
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
        ..StateOverride::default()
    });
    ctx.scene.layers.push(bg);

    let mut text_x = spec.rect.x + 8.0;
    if let Some(icon) = spec.icon {
        let ic_y = spec.rect.y + (spec.rect.height - 14.0) * 0.5;
        ctx.scene.layers.push(icon_layer(
            format!("{}-ic", spec.id),
            Rect::new(spec.rect.x + 8.5, ic_y, 14.0, 14.0),
            icon,
            spec.icon_tint.unwrap_or(tokens.muted),
        ));
        text_x = spec.rect.x + 31.0;
    }

    let mut right_edge = spec.rect.x + spec.rect.width - 8.0;
    if let Some(dot_color) = spec.dot {
        let dot_x = right_edge - 6.0;
        let dot_y = spec.rect.y + (spec.rect.height - 6.0) * 0.5;
        ctx.scene.layers.push(Layer::new(
            format!("{}-dot", spec.id),
            LayerKind::Ellipse {
                rect: Rect::new(dot_x, dot_y, 6.0, 6.0),
                fill: Paint::Solid(dot_color.into()),
                border: None,
            },
        ));
        right_edge = dot_x - 8.0;
    }

    if let Some(val) = spec.value {
        let val_w = (val.chars().count() as f32 * 6.8).clamp(24.0, 96.0);
        let val_x = (right_edge - val_w).max(text_x + 40.0);
        ctx.scene.layers.push(text_layer(
            format!("{}-val", spec.id),
            val,
            Rect::new(val_x, spec.rect.y, right_edge - val_x, spec.rect.height),
            11.5,
            tokens.weights.medium,
            tokens.muted,
            TextAlign::Right,
            tokens,
        ));
        right_edge = val_x - 6.0;
    }

    let label_w = (right_edge - text_x).max(20.0);
    ctx.scene.layers.push(text_layer(
        format!("{}-lbl", spec.id),
        spec.label,
        Rect::new(text_x, spec.rect.y, label_w, spec.rect.height),
        13.0,
        tokens.weights.body,
        tokens.text,
        TextAlign::Left,
        tokens,
    ));
    ctx.maybe_focus_ring(spec.id, spec.rect, radius);
}

pub fn chip_row(ctx: &mut WidgetCtx<'_>, spec: ChipRowSpec<'_>) {
    let tokens = ctx.tokens;
    let radius = tokens.radii.row;
    if spec.clickable {
        let mut bg = Layer::new(
            spec.id,
            LayerKind::RoundedRect {
                rect: spec.rect,
                radii: CornerRadii::uniform(radius),
                fill: Paint::None,
                border: None,
            },
        )
        .with_interactive(AccessibilityInfo::new(
            AccessibilityRole::MenuItem,
            spec.a11y_name,
        ));
        bg.hover_style = Some(StateOverride {
            fill: Some(Paint::Solid(tokens.row_hover.into())),
            ..StateOverride::default()
        });
        bg.pressed_style = Some(StateOverride {
            fill: Some(Paint::Solid(tokens.row_pressed.into())),
            ..StateOverride::default()
        });
        ctx.scene.layers.push(bg);
    }

    let mut left_x = spec.rect.x + 8.0;
    if let Some(dot_color) = spec.live_dot {
        let dy = spec.rect.y + (spec.rect.height - 6.0) * 0.5;
        ctx.scene.layers.push(Layer::new(
            format!("{}-live", spec.id),
            LayerKind::Ellipse {
                rect: Rect::new(left_x + 2.0, dy, 6.0, 6.0),
                fill: Paint::Solid(dot_color.into()),
                border: None,
            },
        ));
        left_x += 13.0;
    }
    let ic_y = spec.rect.y + (spec.rect.height - 13.0) * 0.5;
    ctx.scene.layers.push(icon_layer(
        format!("{}-ic", spec.id),
        Rect::new(left_x, ic_y, 13.0, 13.0),
        spec.icon,
        spec.icon_tint.unwrap_or(tokens.muted),
    ));
    let text_x = left_x + 20.0;

    let mut right_edge = spec.rect.x + spec.rect.width - 8.0;
    let close_rect = if spec.action.is_some() {
        let bx = right_edge - 18.0;
        let by = spec.rect.y + (spec.rect.height - 18.0) * 0.5;
        right_edge = bx - 6.0;
        Some(Rect::new(bx, by, 18.0, 18.0))
    } else {
        None
    };

    if let Some(val) = spec.value {
        let val_w = (val.chars().count() as f32 * 6.8 + 4.0).clamp(28.0, 96.0);
        let val_x = (right_edge - val_w).max(text_x + 40.0);
        ctx.scene.layers.push(text_layer(
            format!("{}-val", spec.id),
            val,
            Rect::new(val_x, spec.rect.y, right_edge - val_x, spec.rect.height),
            11.5,
            tokens.weights.medium,
            tokens.muted,
            TextAlign::Right,
            tokens,
        ));
        right_edge = val_x - 6.0;
    }

    let label_w = (right_edge - text_x).max(20.0);
    ctx.scene.layers.push(text_layer(
        format!("{}-lbl", spec.id),
        spec.label,
        Rect::new(text_x, spec.rect.y, label_w, spec.rect.height),
        12.5,
        tokens.weights.medium,
        tokens.text,
        TextAlign::Left,
        tokens,
    ));

    if spec.clickable {
        ctx.maybe_focus_ring(spec.id, spec.rect, radius);
    }

    if let (Some(ChipAction::Close { id, a11y_name }), Some(btn_rect)) = (spec.action, close_rect) {
        xs_icon_button(
            ctx,
            XsButtonSpec {
                id,
                rect: btn_rect,
                icon: UiIcon::Close,
                a11y_name,
                tint_override: None,
            },
        );
    }
}

pub fn separator(ctx: &mut WidgetCtx<'_>, id: &str, x: f32, y: f32, width: f32) {
    ctx.scene.layers.push(Layer::new(
        id,
        LayerKind::Rect {
            rect: Rect::new(x, y, width, 1.0),
            fill: Paint::Solid(ctx.tokens.sep.into()),
            border: None,
        },
    ));
}
