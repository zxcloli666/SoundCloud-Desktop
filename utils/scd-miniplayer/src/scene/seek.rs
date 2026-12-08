use scd_native_ui::{WidgetCtx, format_duration};
use scd_paint::{
    AccessibilityInfo, AccessibilityRole, Border, Color, CornerRadii, Layer, LayerKind, LayerStyle,
    Paint, Palette, Rect, Shadow,
};

use crate::i18n::text;
use crate::model::MiniPlayerModel;
use crate::scene::colors::DeckColors;
use crate::scene::seek_compact::{draw_compact_seek, draw_waveform_times};
use crate::slot_style::{resolve_color_ref_or, sample_paint_at};
use crate::slots::{LayoutVariant, MiniPlayerLayout, SlotId, WAVEFORM_BAR_COUNT};

pub(crate) fn draw_seek(
    ctx: &mut WidgetCtx<'_>,
    layout: &MiniPlayerLayout,
    model: &MiniPlayerModel,
    dc: &DeckColors,
    pal: &Palette,
    scale: f32,
) -> Option<Rect> {
    match layout.variant {
        LayoutVariant::Normal | LayoutVariant::GameFull => {
            draw_waveform_seek(ctx, layout, model, dc, pal, scale)
        }
        LayoutVariant::GameCompact => draw_compact_seek(ctx, layout, model, dc, pal, scale),
    }
}

pub(crate) fn format_right_time(pos: f64, dur: f64, show_remaining: bool) -> String {
    if show_remaining && dur > 0.0 {
        format!("-{}", format_duration((dur - pos).max(0.0)))
    } else {
        format_duration(dur)
    }
}

fn draw_waveform_seek(
    ctx: &mut WidgetCtx<'_>,
    layout: &MiniPlayerLayout,
    model: &MiniPlayerModel,
    dc: &DeckColors,
    pal: &Palette,
    scale: f32,
) -> Option<Rect> {
    let slot = layout.slot(SlotId::Seek)?;
    let bay = slot.rect;
    let ov = &slot.style;
    let light_perf = model.perf_mode == scd_settings::PerfMode::Light;
    let opacity = (if model.click_through { 0.72 } else { 1.0 }) * ov.opacity.unwrap_or(1.0);

    let bay_radii = ov.radii.unwrap_or(CornerRadii::uniform(10.0));
    let bay_fill = ov
        .fill
        .clone()
        .unwrap_or_else(|| Paint::Solid(dc.bay_bg.into()));
    let bay_border = ov
        .border
        .clone()
        .or_else(|| Some(Border::solid(1.0, dc.bay_border)));

    ctx.scene.layers.push(
        Layer::new(
            "seek-bay",
            LayerKind::RoundedRect {
                rect: bay,
                radii: bay_radii,
                fill: bay_fill,
                border: bay_border,
            },
        )
        .with_style(LayerStyle {
            opacity,
            shadows: if light_perf {
                Vec::new()
            } else {
                ov.shadows.clone()
            },
            glows: if light_perf {
                Vec::new()
            } else {
                ov.glows.clone()
            },
            ..LayerStyle::default()
        }),
    );

    let bars_rect = Rect::new(bay.x + 9.0, bay.y + 7.0, bay.width - 18.0, 24.0);
    let (pos, dur, disabled, bars, ab_loop) = match &model.track {
        Some(t) if model.logged_in => (
            t.position_sec,
            t.duration_sec,
            t.duration_sec <= 0.0 || model.click_through,
            t.waveform_bars.as_slice(),
            t.ab_loop,
        ),
        _ => (0.0, 0.0, true, &[][..], None),
    };
    let ratio = if dur > 0.0 {
        (pos / dur).clamp(0.0, 1.0) as f32
    } else {
        0.0
    };

    let elapsed_txt = format_duration(pos);
    let total_txt = format_right_time(pos, dur, model.show_remaining);

    let mut a11y = AccessibilityInfo::new(AccessibilityRole::Slider, text(model.lang, "seek"));
    a11y.value = Some(format!("{elapsed_txt} / {}", format_duration(dur)));
    a11y.disabled = disabled;
    let mut hit = Layer::new(
        SlotId::Seek.as_str(),
        LayerKind::Rect {
            rect: bars_rect.inflate(0.0, 4.0),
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

    let px_scale = scale.max(1.0);
    let head_x = bars_rect.x + (((bars_rect.width * ratio) * px_scale).round() / px_scale);

    let gap = 2.0f32;
    let count = WAVEFORM_BAR_COUNT;
    let bar_w = ((bars_rect.width - gap * (count as f32 - 1.0)) / count as f32).max(1.5);
    let played_fallback = resolve_color_ref_or(ov.accent.as_ref(), pal, ctx.tokens.accent);

    for idx in 0..count {
        let amp = bars
            .get(idx)
            .copied()
            .unwrap_or_else(|| idle_bar_height(idx, count));
        let bh = (amp * bars_rect.height)
            .round()
            .clamp(3.0, bars_rect.height);
        let bx = bars_rect.x + idx as f32 * (bar_w + gap);
        let by = bars_rect.bottom() - bh;
        let is_played = dur > 0.0 && (bx + bar_w * 0.5) <= head_x;
        let t = idx as f32 / (count.saturating_sub(1).max(1) as f32);
        let base_color = if is_played {
            match &ov.bar_fill {
                Some(p) => sample_paint_at(p, pal, t, played_fallback),
                None => played_fallback,
            }
        } else {
            match &ov.track_fill {
                Some(p) => sample_paint_at(p, pal, t, dc.bar_idle),
                None => dc.bar_idle,
            }
        };
        ctx.scene.layers.push(Layer::new(
            format!("seek-bar-{idx}"),
            LayerKind::RoundedRect {
                rect: Rect::new(bx, by, bar_w, bh),
                radii: CornerRadii::uniform(1.5),
                fill: Paint::Solid(base_color.with_alpha(opacity).into()),
                border: None,
            },
        ));
    }

    let ab_range_rect = if let Some(ab) = ab_loop
        && dur > 0.0
    {
        let xa = bars_rect.x + ((ab.a / dur).clamp(0.0, 1.0) as f32) * bars_rect.width;
        let xb =
            ab.b.map(|b| bars_rect.x + ((b / dur).clamp(0.0, 1.0) as f32) * bars_rect.width)
                .unwrap_or(xa + 2.0);
        Some(Rect::new(
            xa.min(xb),
            bars_rect.y,
            (xb - xa).abs().max(2.0),
            bars_rect.height,
        ))
    } else {
        None
    };
    ctx.scene.layers.push(
        Layer::new(
            "seek-ab-range",
            LayerKind::RoundedRect {
                rect: ab_range_rect.unwrap_or(Rect::new(bars_rect.x, bars_rect.y, 1.0, 1.0)),
                radii: CornerRadii::uniform(3.0),
                fill: Paint::Solid(played_fallback.with_alpha(0.16).into()),
                border: None,
            },
        )
        .with_style(LayerStyle {
            visible: ab_range_rect.is_some(),
            ..LayerStyle::default()
        }),
    );

    let head_rect = Rect::new(
        (head_x - 0.75).clamp(bars_rect.x, bars_rect.right() - 1.5),
        bars_rect.y - 2.0,
        1.5,
        bars_rect.height + 3.0,
    );
    let mut head_style = LayerStyle {
        visible: dur > 0.0,
        opacity,
        ..LayerStyle::default()
    };
    if !model.click_through && !light_perf {
        head_style.shadows.push(Shadow::new(
            0.0,
            0.0,
            6.0,
            0.0,
            played_fallback.with_alpha(0.72),
        ));
    }
    let head_color = resolve_color_ref_or(
        ov.fg.as_ref(),
        pal,
        if ctx.tokens.is_dark {
            Color::WHITE.with_alpha(0.95)
        } else {
            played_fallback
        },
    );
    ctx.scene.layers.push(
        Layer::new(
            "seek-playhead",
            LayerKind::RoundedRect {
                rect: head_rect,
                radii: CornerRadii::uniform(1.0),
                fill: Paint::Solid(head_color.into()),
                border: None,
            },
        )
        .with_style(head_style),
    );

    draw_waveform_times(
        ctx,
        layout,
        pal,
        bay,
        bars_rect,
        &elapsed_txt,
        &total_txt,
        opacity,
        disabled,
    );
    if !disabled {
        ctx.maybe_focus_ring(SlotId::Seek.as_str(), bars_rect.inflate(2.0, 2.0), 4.0);
    }
    Some(bars_rect)
}

fn idle_bar_height(idx: usize, total: usize) -> f32 {
    let t = idx as f32 / total.max(1) as f32;
    let wave = (t * std::f32::consts::PI).sin();
    (0.16 + wave * 0.22).clamp(0.12, 0.5)
}
