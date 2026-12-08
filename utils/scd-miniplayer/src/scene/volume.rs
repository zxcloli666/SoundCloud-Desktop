use scd_native_ui::{UiIcon, WidgetCtx, icon_layer};
use scd_paint::{
    AccessibilityInfo, AccessibilityRole, Border, CornerRadii, FontWeight, Layer, LayerKind,
    LayerStyle, Paint, Rect, StateOverride, TextAlign,
};

use crate::i18n::text;
use crate::model::MiniPlayerModel;
use crate::scene::colors::DeckColors;
use crate::scene::style::mono_text;
use crate::slots::{MiniPlayerLayout, SlotId, VOLUME_SEGMENTS};

pub(crate) fn draw_full_volume(
    ctx: &mut WidgetCtx<'_>,
    layout: &MiniPlayerLayout,
    model: &MiniPlayerModel,
    dc: &DeckColors,
    hovered: bool,
    opacity: f32,
) -> (Option<Rect>, Option<Rect>) {
    let Some(bay) = layout.rect(SlotId::Volume) else {
        return (None, None);
    };
    let muted = model.volume == 0;
    let hi = hovered && !model.click_through;
    let bg = if hi {
        ctx.tokens.accent.with_alpha(0.08)
    } else {
        dc.bay_bg
    };
    let border = if hi {
        ctx.tokens.accent.with_alpha(0.44)
    } else {
        dc.bay_border
    };
    ctx.scene.layers.push(
        Layer::new(
            SlotId::Volume.as_str(),
            LayerKind::RoundedRect {
                rect: bay,
                radii: CornerRadii::uniform(8.0),
                fill: Paint::Solid(bg.into()),
                border: Some(Border::solid(1.0, border)),
            },
        )
        .with_style(LayerStyle {
            opacity,
            ..LayerStyle::default()
        }),
    );

    if let Some(mute_rect) = layout.rect(SlotId::VolumeMute) {
        let lbl = text(model.lang, if muted { "unmute" } else { "mute" });
        let mut btn = Layer::new(
            SlotId::VolumeMute.as_str(),
            LayerKind::RoundedRect {
                rect: mute_rect,
                radii: CornerRadii::uniform(5.0),
                fill: Paint::None,
                border: None,
            },
        );
        if !model.click_through {
            btn = btn.with_interactive(AccessibilityInfo::new(AccessibilityRole::Button, &lbl));
            btn.hover_style = Some(StateOverride {
                fill: Some(Paint::Solid(dc.key_hover.into())),
                ..StateOverride::default()
            });
        }
        ctx.scene.layers.push(btn);

        let tint = if muted {
            ctx.tokens.bad
        } else if hi {
            ctx.tokens.text
        } else {
            ctx.tokens.ink.with_alpha(0.72)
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
            tint.with_alpha(opacity),
        ));
    }

    let meter_rect = layout.rect(SlotId::VolumeMeter);
    if let Some(meter) = meter_rect {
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

        let lit = (((f32::from(model.volume) / 100.0) * VOLUME_SEGMENTS as f32).ceil() as usize)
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
            let color = if on {
                if hi { ctx.tokens.accent } else { dc.vol_seg_on }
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

    if let Some(val_rect) = layout.rect(SlotId::VolumeValue) {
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
            ctx.tokens.ink.with_alpha(0.72)
        };
        ctx.scene.layers.push(mono_text(
            SlotId::VolumeValue.as_str(),
            &disp,
            val_rect,
            10.0,
            FontWeight(650),
            fg.with_alpha(opacity),
            TextAlign::Right,
            0.0,
        ));
    }

    (Some(bay), meter_rect)
}

pub(crate) fn draw_compact_volume(
    ctx: &mut WidgetCtx<'_>,
    layout: &MiniPlayerLayout,
    model: &MiniPlayerModel,
    dc: &DeckColors,
) -> Option<Rect> {
    let vol = layout.rect(SlotId::Volume)?;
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
        ctx.tokens.ink.with_alpha(0.54)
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
