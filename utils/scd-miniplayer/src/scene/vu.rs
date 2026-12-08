use std::time::Duration;

use scd_native_ui::WidgetCtx;
use scd_paint::{
    AnimProperty, Animation, Border, CornerRadii, CubicBezier, Easing, Keyframe, Layer, LayerKind,
    LayerStyle, Paint, Palette, Rect, Repeat,
};

use crate::model::MiniPlayerModel;
use crate::scene::colors::DeckColors;
use crate::slot_style::resolve_color_ref_or;
use crate::slots::{SlotId, SlotStyleOverride};

#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_vu_badge(
    ctx: &mut WidgetCtx<'_>,
    rect: Rect,
    ov: &SlotStyleOverride,
    model: &MiniPlayerModel,
    playing: bool,
    dc: &DeckColors,
    pal: &Palette,
    row_opacity: f32,
) {
    ctx.scene.layers.push(
        Layer::new(
            SlotId::VuMeter.as_str(),
            LayerKind::RoundedRect {
                rect,
                radii: ov.radii.unwrap_or(CornerRadii::uniform(4.0)),
                fill: ov
                    .fill
                    .clone()
                    .unwrap_or_else(|| Paint::Solid(dc.vu_bg.into())),
                border: ov
                    .border
                    .clone()
                    .or_else(|| Some(Border::solid(1.0, dc.vu_border))),
            },
        )
        .with_style(LayerStyle {
            opacity: row_opacity * ov.opacity.unwrap_or(1.0),
            ..LayerStyle::default()
        }),
    );

    let animate = playing && model.animations_allowed() && !model.click_through;
    let bar_alpha = if playing { 1.0 } else { 0.65 } * row_opacity;
    let bar_color = resolve_color_ref_or(ov.accent.as_ref(), pal, ctx.tokens.accent);
    let bars = [
        (3.5f32, 5.0f32, 680u64, 0.42f32),
        (7.5, 8.0, 540, 0.38),
        (11.5, 4.0, 760, 0.48),
    ];
    for (idx, (dx, bh, dur_ms, lo)) in bars.into_iter().enumerate() {
        let bar_rect = Rect::new(rect.x + dx, rect.bottom() - 2.0 - bh, 2.0, bh);
        let mut bar = Layer::new(
            format!("vu-bar-{idx}"),
            LayerKind::RoundedRect {
                rect: bar_rect,
                radii: CornerRadii::uniform(1.0),
                fill: Paint::Solid(bar_color.with_alpha(bar_alpha).into()),
                border: None,
            },
        );
        if animate {
            let ease = Easing::CubicBezier(CubicBezier::EASE_IN_OUT);
            bar.animations.push(Animation {
                property: AnimProperty::ScaleY,
                duration: Duration::from_millis(dur_ms),
                delay: Duration::ZERO,
                repeat: Repeat::Infinite,
                alternate: true,
                paused: false,
                keyframes: vec![
                    Keyframe::float(0.0, 1.0, ease),
                    Keyframe::float(1.0, lo, ease),
                ],
            });
        }
        ctx.scene.layers.push(bar);
    }
}
