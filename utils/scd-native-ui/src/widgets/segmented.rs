use scd_paint::{
    AccessibilityInfo, AccessibilityRole, CornerRadii, Layer, LayerKind, LayerStyle, Paint, Rect,
    Shadow, StateOverride, TextAlign,
};

use crate::widgets::{WidgetCtx, text_layer};

pub struct SegmentItem<'a> {
    pub id: &'a str,
    pub label: &'a str,
    pub width: f32,
    pub active: bool,
    pub disabled: bool,
    pub a11y_name: &'a str,
}

const SEG_PAD: f32 = 2.0;
const SEG_GAP: f32 = 2.0;

pub fn segmented_total_width(items: &[SegmentItem<'_>]) -> f32 {
    if items.is_empty() {
        return 0.0;
    }
    let sum: f32 = items.iter().map(|i| i.width).sum();
    sum + SEG_PAD * 2.0 + SEG_GAP * (items.len().saturating_sub(1) as f32)
}

pub fn segmented_control(
    ctx: &mut WidgetCtx<'_>,
    id: &str,
    origin_x: f32,
    origin_y: f32,
    height: f32,
    items: &[SegmentItem<'_>],
) {
    let tokens = ctx.tokens;
    let total_w = segmented_total_width(items);
    let outer = Rect::new(origin_x, origin_y, total_w, height);
    ctx.scene.layers.push(Layer::new(
        id,
        LayerKind::RoundedRect {
            rect: outer,
            radii: CornerRadii::uniform(tokens.radii.seg_outer),
            fill: Paint::Solid(tokens.seg_bg.into()),
            border: None,
        },
    ));

    let btn_h = (height - SEG_PAD * 2.0).max(12.0);
    let mut x = origin_x + SEG_PAD;
    for item in items {
        let btn_rect = Rect::new(x, origin_y + SEG_PAD, item.width, btn_h);
        let fill = if item.active {
            Paint::Solid(tokens.seg_active_bg.into())
        } else {
            Paint::None
        };
        let mut style = LayerStyle::default();
        if item.active && tokens.seg_active_bg.a == 255 {
            style
                .shadows
                .push(Shadow::new(0.0, 1.0, 2.5, 0.0, tokens.seg_active_shadow));
        }
        if item.disabled {
            style.opacity = 0.42;
        }
        let mut a11y = AccessibilityInfo::new(AccessibilityRole::Toggle, item.a11y_name);
        a11y.checked = Some(item.active);
        a11y.disabled = item.disabled;
        let mut btn = Layer::new(
            item.id,
            LayerKind::RoundedRect {
                rect: btn_rect,
                radii: CornerRadii::uniform(tokens.radii.seg_inner),
                fill,
                border: None,
            },
        )
        .with_style(style);
        if !item.disabled {
            btn = btn.with_interactive(a11y);
            if !item.active {
                btn.hover_style = Some(StateOverride {
                    fill: Some(Paint::Solid(tokens.row_hover.into())),
                    ..StateOverride::default()
                });
            }
            btn.pressed_style = Some(StateOverride {
                scale: Some(0.96),
                ..StateOverride::default()
            });
        } else {
            btn.accessibility = Some(a11y);
        }
        ctx.scene.layers.push(btn);

        let fg = if item.active {
            tokens.seg_active_fg
        } else if item.disabled {
            tokens.subtle
        } else {
            tokens.muted
        };
        let weight = if tokens.is_dark {
            tokens.weights.semibold
        } else {
            tokens.weights.bold
        };
        ctx.scene.layers.push(text_layer(
            format!("{}-lbl", item.id),
            item.label,
            btn_rect,
            11.0,
            weight,
            fg,
            TextAlign::Center,
            tokens,
        ));
        if !item.disabled {
            ctx.maybe_focus_ring(item.id, btn_rect, tokens.radii.seg_inner);
        }
        x += item.width + SEG_GAP;
    }
}
