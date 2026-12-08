use scd_native_ui::{WidgetCtx, format_duration};
use scd_paint::{
    AccessibilityInfo, AccessibilityRole, CornerRadii, FontWeight, Layer, LayerKind, LayerStyle,
    Paint, Rect, TextAlign,
};

use crate::i18n::text;
use crate::model::MiniPlayerModel;
use crate::scene::colors::DeckColors;
use crate::scene::seek::format_right_time;
use crate::scene::style::mono_text;
use crate::slots::{MiniPlayerLayout, SlotId};

pub(crate) fn draw_compact_seek(
    ctx: &mut WidgetCtx<'_>,
    layout: &MiniPlayerLayout,
    model: &MiniPlayerModel,
    dc: &DeckColors,
    scale: f32,
) -> Option<Rect> {
    let rail = layout.rect(SlotId::Seek)?;
    let opacity = if model.click_through { 0.78 } else { 1.0 };

    let (pos, dur, disabled) = match &model.track {
        Some(t) if model.logged_in => (
            t.position_sec,
            t.duration_sec,
            t.duration_sec <= 0.0 || model.click_through,
        ),
        _ => (0.0, 0.0, true),
    };
    let ratio = if dur > 0.0 {
        (pos / dur).clamp(0.0, 1.0) as f32
    } else {
        0.0
    };
    let elapsed_txt = format_duration(pos);
    let total_txt = format_right_time(pos, dur, model.show_remaining);

    if let Some(el_rect) = layout.rect(SlotId::TimeElapsed) {
        ctx.scene.layers.push(mono_text(
            SlotId::TimeElapsed.as_str(),
            &elapsed_txt,
            el_rect,
            9.5,
            FontWeight::SEMIBOLD,
            ctx.tokens.ink.with_alpha(0.84 * opacity),
            TextAlign::Left,
            0.0,
        ));
    }

    let hit_rect = Rect::new(rail.x, rail.y - 6.0, rail.width, rail.height + 12.0);
    let mut a11y = AccessibilityInfo::new(AccessibilityRole::Slider, text(model.lang, "seek"));
    a11y.value = Some(format!("{elapsed_txt} / {}", format_duration(dur)));
    a11y.disabled = disabled;
    let mut hit = Layer::new(
        SlotId::Seek.as_str(),
        LayerKind::Rect {
            rect: hit_rect,
            fill: Paint::None,
            border: None,
        },
    );
    if !disabled {
        hit = hit.with_interactive(a11y);
    } else {
        hit.accessibility = Some(a11y);
    }
    ctx.scene.layers.push(hit);

    let radius = rail.height * 0.5;
    ctx.scene.layers.push(Layer::new(
        "seek-rail",
        LayerKind::RoundedRect {
            rect: rail,
            radii: CornerRadii::uniform(radius),
            fill: Paint::Solid(dc.vol_seg_idle.with_alpha(opacity).into()),
            border: None,
        },
    ));

    let px_scale = scale.max(1.0);
    let quantized_w = ((rail.width * ratio) * px_scale).round() / px_scale;
    let fill_w = if quantized_w > 0.0 {
        quantized_w.max(rail.height).min(rail.width)
    } else {
        0.0
    };
    ctx.scene.layers.push(
        Layer::new(
            "seek-fill",
            LayerKind::RoundedRect {
                rect: Rect::new(rail.x, rail.y, fill_w.max(1.0), rail.height),
                radii: CornerRadii::uniform(radius),
                fill: Paint::Solid(ctx.tokens.accent.with_alpha(opacity).into()),
                border: None,
            },
        )
        .with_style(LayerStyle {
            visible: fill_w > 0.0,
            ..LayerStyle::default()
        }),
    );

    if let Some(tot_rect) = layout.rect(SlotId::TimeTotal) {
        let mut tot = mono_text(
            SlotId::TimeTotal.as_str(),
            &total_txt,
            tot_rect,
            9.5,
            FontWeight::SEMIBOLD,
            ctx.tokens.ink.with_alpha(0.56 * opacity),
            TextAlign::Right,
            0.0,
        );
        if !disabled {
            tot = tot.with_interactive(AccessibilityInfo::new(
                AccessibilityRole::Button,
                &total_txt,
            ));
        }
        ctx.scene.layers.push(tot);
    }

    Some(rail)
}
