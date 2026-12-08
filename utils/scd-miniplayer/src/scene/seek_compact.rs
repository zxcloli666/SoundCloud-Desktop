use scd_native_ui::{WidgetCtx, format_duration};
use scd_paint::{
    AccessibilityInfo, AccessibilityRole, CornerRadii, FontWeight, Layer, LayerKind, LayerStyle,
    Paint, Palette, Rect, TextAlign,
};

use crate::i18n::text;
use crate::model::MiniPlayerModel;
use crate::scene::colors::DeckColors;
use crate::scene::seek::format_right_time;
use crate::scene::style::mono_text;
use crate::slot_style::resolve_color_ref_or;
use crate::slots::{MiniPlayerLayout, SlotId};

pub(crate) fn draw_compact_seek(
    ctx: &mut WidgetCtx<'_>,
    layout: &MiniPlayerLayout,
    model: &MiniPlayerModel,
    dc: &DeckColors,
    pal: &Palette,
    scale: f32,
) -> Option<Rect> {
    let slot = layout.slot(SlotId::Seek)?;
    let rail = slot.rect;
    let ov = &slot.style;
    let opacity = (if model.click_through { 0.78 } else { 1.0 }) * ov.opacity.unwrap_or(1.0);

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

    if let Some(el_slot) = layout.slot(SlotId::TimeElapsed) {
        let fg = resolve_color_ref_or(
            el_slot.style.fg.as_ref(),
            pal,
            ctx.tokens.ink.with_alpha(0.84),
        );
        ctx.scene.layers.push(mono_text(
            SlotId::TimeElapsed.as_str(),
            &elapsed_txt,
            el_slot.rect,
            el_slot.style.font_size.unwrap_or(9.5),
            FontWeight(el_slot.style.font_weight.unwrap_or(600)),
            fg.with_alpha(opacity),
            TextAlign::Left,
            el_slot.style.letter_spacing.unwrap_or(0.0),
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
    let track_paint = ov
        .track_fill
        .clone()
        .unwrap_or_else(|| Paint::Solid(dc.vol_seg_idle.into()));
    ctx.scene.layers.push(
        Layer::new(
            "seek-rail",
            LayerKind::RoundedRect {
                rect: rail,
                radii: CornerRadii::uniform(radius),
                fill: track_paint,
                border: None,
            },
        )
        .with_style(LayerStyle {
            opacity,
            ..LayerStyle::default()
        }),
    );

    let px_scale = scale.max(1.0);
    let quantized_w = ((rail.width * ratio) * px_scale).round() / px_scale;
    let fill_w = if quantized_w > 0.0 {
        quantized_w.max(rail.height).min(rail.width)
    } else {
        0.0
    };
    let bar_paint = ov.bar_fill.clone().unwrap_or_else(|| {
        Paint::Solid(resolve_color_ref_or(ov.accent.as_ref(), pal, ctx.tokens.accent).into())
    });
    ctx.scene.layers.push(
        Layer::new(
            "seek-fill",
            LayerKind::RoundedRect {
                rect: Rect::new(rail.x, rail.y, fill_w.max(1.0), rail.height),
                radii: CornerRadii::uniform(radius),
                fill: bar_paint,
                border: None,
            },
        )
        .with_style(LayerStyle {
            visible: fill_w > 0.0,
            opacity,
            ..LayerStyle::default()
        }),
    );

    if let Some(tot_slot) = layout.slot(SlotId::TimeTotal) {
        let fg = resolve_color_ref_or(
            tot_slot.style.fg.as_ref(),
            pal,
            ctx.tokens.ink.with_alpha(0.56),
        );
        let mut tot = mono_text(
            SlotId::TimeTotal.as_str(),
            &total_txt,
            tot_slot.rect,
            tot_slot.style.font_size.unwrap_or(9.5),
            FontWeight(tot_slot.style.font_weight.unwrap_or(600)),
            fg.with_alpha(opacity),
            TextAlign::Right,
            tot_slot.style.letter_spacing.unwrap_or(0.0),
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

#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_waveform_times(
    ctx: &mut WidgetCtx<'_>,
    layout: &MiniPlayerLayout,
    pal: &Palette,
    bay: Rect,
    bars_rect: Rect,
    elapsed_txt: &str,
    total_txt: &str,
    opacity: f32,
    disabled: bool,
) {
    let el_slot = layout.slot(SlotId::TimeElapsed);
    let tot_slot = layout.slot(SlotId::TimeTotal);
    let elapsed_rect =
        el_slot
            .map(|s| s.rect)
            .unwrap_or(Rect::new(bars_rect.x, bay.bottom() - 17.0, 64.0, 12.0));
    let total_rect = tot_slot.map(|s| s.rect).unwrap_or(Rect::new(
        bars_rect.right() - 64.0,
        bay.bottom() - 17.0,
        64.0,
        12.0,
    ));
    let el_fg = resolve_color_ref_or(
        el_slot.and_then(|s| s.style.fg.as_ref()),
        pal,
        ctx.tokens.ink.with_alpha(0.88),
    );
    ctx.scene.layers.push(mono_text(
        SlotId::TimeElapsed.as_str(),
        elapsed_txt,
        elapsed_rect,
        el_slot.and_then(|s| s.style.font_size).unwrap_or(10.0),
        FontWeight(el_slot.and_then(|s| s.style.font_weight).unwrap_or(600)),
        el_fg.with_alpha(opacity),
        TextAlign::Left,
        el_slot.and_then(|s| s.style.letter_spacing).unwrap_or(0.0),
    ));

    let tot_fg = resolve_color_ref_or(
        tot_slot.and_then(|s| s.style.fg.as_ref()),
        pal,
        ctx.tokens.ink.with_alpha(0.48),
    );
    let mut total_layer = mono_text(
        SlotId::TimeTotal.as_str(),
        total_txt,
        total_rect,
        tot_slot.and_then(|s| s.style.font_size).unwrap_or(10.0),
        FontWeight(tot_slot.and_then(|s| s.style.font_weight).unwrap_or(600)),
        tot_fg.with_alpha(opacity),
        TextAlign::Right,
        tot_slot.and_then(|s| s.style.letter_spacing).unwrap_or(0.0),
    );
    if !disabled {
        total_layer = total_layer
            .with_interactive(AccessibilityInfo::new(AccessibilityRole::Button, total_txt));
    }
    ctx.scene.layers.push(total_layer);
}
