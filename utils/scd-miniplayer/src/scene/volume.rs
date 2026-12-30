use scd_native_ui::{UiIcon, WidgetCtx, icon_layer};
use scd_paint::{
    AccessibilityInfo, AccessibilityRole, Border, CornerRadii, FontWeight, Layer, LayerKind,
    LayerStyle, Paint, Palette, Rect, StateOverride, TextAlign,
};

use crate::i18n::text;
use crate::model::MiniPlayerModel;
use crate::scene::colors::DeckColors;
use crate::scene::style::mono_text;
use crate::slot_style::{resolve_color_ref_or, sample_paint_at};
use crate::slots::{MiniPlayerLayout, SlotId, VOLUME_SEGMENTS};

pub(crate) fn draw_full_volume(
    ctx: &mut WidgetCtx<'_>,
    layout: &MiniPlayerLayout,
    model: &MiniPlayerModel,
    dc: &DeckColors,
    pal: &Palette,
    hovered: bool,
    opacity: f32,
) -> (Option<Rect>, Option<Rect>) {
    let Some(bay_slot) = layout.slot(SlotId::Volume) else {
        return (None, None);
    };
    let bay = bay_slot.rect;
    let bay_ov = &bay_slot.style;
    let light_perf = model.perf_mode == scd_settings::PerfMode::Light;
    let muted = model.volume == 0;
    let hi = hovered && !model.click_through;
    let fill = if hi {
        bay_ov
            .hover
            .as_ref()
            .and_then(|h| h.fill.clone())
            .unwrap_or_else(|| Paint::Solid(ctx.tokens.accent.with_alpha(0.08).into()))
    } else {
        bay_ov
            .fill
            .clone()
            .unwrap_or_else(|| Paint::Solid(dc.bay_bg.into()))
    };
    let border = if hi {
        bay_ov
            .hover
            .as_ref()
            .and_then(|h| h.border.clone())
            .or_else(|| Some(Border::solid(1.0, ctx.tokens.accent.with_alpha(0.44))))
    } else {
        bay_ov
            .border
            .clone()
            .or_else(|| Some(Border::solid(1.0, dc.bay_border)))
    };
    ctx.scene.layers.push(
        Layer::new(
            SlotId::Volume.as_str(),
            LayerKind::RoundedRect {
                rect: bay,
                radii: bay_ov.radii.unwrap_or(CornerRadii::uniform(8.0)),
                fill,
                border,
            },
        )
        .with_style(LayerStyle {
            opacity: opacity * bay_ov.opacity.unwrap_or(1.0),
            shadows: if light_perf {
                Vec::new()
            } else {
                bay_ov.shadows.clone()
            },
            glows: if light_perf {
                Vec::new()
            } else {
                bay_ov.glows.clone()
            },
            ..LayerStyle::default()
        }),
    );

    if let Some(mute_slot) = layout.slot(SlotId::VolumeMute) {
        let mute_rect = mute_slot.rect;
        let lbl = text(model.lang, if muted { "unmute" } else { "mute" });
        let mut btn = Layer::new(
            SlotId::VolumeMute.as_str(),
            LayerKind::RoundedRect {
                rect: mute_rect,
                radii: mute_slot.style.radii.unwrap_or(CornerRadii::uniform(5.0)),
                fill: mute_slot.style.fill.clone().unwrap_or(Paint::None),
                border: mute_slot.style.border.clone(),
            },
        );
        if !model.click_through {
            btn = btn.with_interactive(AccessibilityInfo::new(AccessibilityRole::Button, &lbl));
            btn.hover_style =
                Some(
                    mute_slot
                        .style
                        .hover
                        .clone()
                        .unwrap_or_else(|| StateOverride {
                            fill: Some(Paint::Solid(dc.key_hover.into())),
                            ..StateOverride::default()
                        }),
                );
        }
        ctx.scene.layers.push(btn);

        let base_tint = if muted {
            ctx.tokens.bad
        } else if hi {
            ctx.tokens.text
        } else {
            resolve_color_ref_or(
                mute_slot.style.fg.as_ref(),
                pal,
                ctx.tokens.ink.with_alpha(0.72),
            )
        };
        ctx.scene.layers.push(icon_layer(
            "vol-mute-ic",
            Rect::new(
                mute_rect.x + (mute_rect.width - 13.0) * 0.5,
                mute_rect.y + (mute_rect.height - 13.0) * 0.5,
                13.0,
                13.0,
            ),
            volume_icon(model.volume),
            base_tint.with_alpha(opacity),
        ));
    }

    let meter_slot = layout.slot(SlotId::VolumeMeter);
    let meter_rect = meter_slot.map(|s| s.rect);
    if let Some(slot) = meter_slot {
        let meter = slot.rect;
        let mut a11y =
            AccessibilityInfo::new(AccessibilityRole::Slider, text(model.lang, "volume"));
        a11y.value = Some(format!("{}%", model.volume));
        a11y.disabled = model.click_through;
        let mut hit = Layer::new(
            SlotId::VolumeMeter.as_str(),
            LayerKind::Rect {
                rect: meter.inflate(0.0, 5.0),
                fill: Paint::None,
                border: None,
            },
        );
        if !model.click_through {
            hit = hit.with_interactive(a11y);
        } else {
            hit.accessibility = Some(a11y);
        }
        ctx.scene.layers.push(hit);

        let max_vol = f32::from(model.max_volume());
        let lit = (((f32::from(model.volume) / max_vol) * VOLUME_SEGMENTS as f32).ceil() as usize)
            .min(VOLUME_SEGMENTS);
        let gap = 2.5f32;
        let seg_w = ((meter.width - gap * (VOLUME_SEGMENTS as f32 - 1.0)) / VOLUME_SEGMENTS as f32)
            .max(2.0);
        for idx in 0..VOLUME_SEGMENTS {
            let is_mid = idx == 4 || idx == 9;
            let sh = if is_mid { 12.0 } else { 10.0 };
            let sx = meter.x + idx as f32 * (seg_w + gap);
            let sy = meter.y + (meter.height - sh) * 0.5;
            let on = idx < lit;
            let t = idx as f32 / (VOLUME_SEGMENTS.saturating_sub(1).max(1) as f32);
            let color = if on {
                if hi {
                    ctx.tokens.accent
                } else if let Some(p) = &slot.style.bar_fill {
                    sample_paint_at(p, pal, t, dc.vol_seg_on)
                } else {
                    dc.vol_seg_on
                }
            } else if let Some(p) = &slot.style.track_fill {
                sample_paint_at(p, pal, t, dc.vol_seg_idle)
            } else {
                dc.vol_seg_idle
            };
            ctx.scene.layers.push(Layer::new(
                format!("vol-seg-{idx}"),
                LayerKind::RoundedRect {
                    rect: Rect::new(sx, sy, seg_w, sh),
                    radii: CornerRadii::uniform(1.5),
                    fill: Paint::Solid(color.with_alpha(opacity).into()),
                    border: None,
                },
            ));
        }
    }

    if let Some(val_slot) = layout.slot(SlotId::VolumeValue) {
        let disp = if model.volume < 10 {
            format!("0{}", model.volume)
        } else {
            model.volume.to_string()
        };
        let fg = if muted {
            ctx.tokens.bad
        } else if hi {
            ctx.tokens.accent
        } else {
            resolve_color_ref_or(
                val_slot.style.fg.as_ref(),
                pal,
                ctx.tokens.ink.with_alpha(0.72),
            )
        };
        ctx.scene.layers.push(mono_text(
            SlotId::VolumeValue.as_str(),
            &disp,
            val_slot.rect,
            val_slot.style.font_size.unwrap_or(10.0),
            FontWeight(val_slot.style.font_weight.unwrap_or(650)),
            fg.with_alpha(opacity),
            TextAlign::Right,
            val_slot.style.letter_spacing.unwrap_or(0.0),
        ));
    }

    (Some(bay), meter_rect)
}

pub(crate) fn draw_compact_volume(
    ctx: &mut WidgetCtx<'_>,
    layout: &MiniPlayerLayout,
    model: &MiniPlayerModel,
    dc: &DeckColors,
    pal: &Palette,
) -> Option<Rect> {
    let slot = layout.slot(SlotId::Volume)?;
    let vol = slot.rect;
    let opacity = if model.click_through { 0.78 } else { 1.0 };
    ctx.scene.layers.push(Layer::new(
        "gm-vol-div",
        LayerKind::Rect {
            rect: Rect::new(vol.x - 5.0, vol.y + 2.0, 1.0, 10.0),
            fill: Paint::Solid(dc.divider.with_alpha(opacity).into()),
            border: None,
        },
    ));
    let mut hit = Layer::new(
        SlotId::VolumeMute.as_str(),
        LayerKind::Rect {
            rect: vol.inflate(2.0, 4.0),
            fill: Paint::None,
            border: None,
        },
    );
    if !model.click_through {
        hit = hit.with_interactive(AccessibilityInfo::new(
            AccessibilityRole::Button,
            text(
                model.lang,
                if model.volume == 0 { "unmute" } else { "mute" },
            ),
        ));
    }
    ctx.scene.layers.push(hit);

    let fg = if model.volume == 0 {
        ctx.tokens.bad
    } else {
        resolve_color_ref_or(slot.style.fg.as_ref(), pal, ctx.tokens.ink.with_alpha(0.54))
    }
    .with_alpha(opacity);
    let text_str = model.volume.to_string();
    let num_w = if model.volume >= 100 { 20.0 } else { 15.0 };
    let ic_x = (vol.right() - num_w - 14.0).max(vol.x);
    ctx.scene.layers.push(icon_layer(
        "gm-vol-ic",
        Rect::new(ic_x, vol.y + 1.5, 11.0, 11.0),
        volume_icon(model.volume),
        fg,
    ));
    ctx.scene.layers.push(mono_text(
        SlotId::VolumeValue.as_str(),
        text_str,
        Rect::new(vol.right() - num_w, vol.y, num_w, vol.height),
        9.5,
        FontWeight::SEMIBOLD,
        fg,
        TextAlign::Right,
        0.0,
    ));
    Some(vol)
}

fn volume_icon(volume: u8) -> UiIcon {
    if volume == 0 {
        UiIcon::VolumeMute
    } else if volume < 50 {
        UiIcon::VolumeLow
    } else {
        UiIcon::VolumeHigh
    }
}
