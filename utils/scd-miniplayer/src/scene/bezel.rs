use std::time::Duration;

use scd_native_ui::{UiIcon, WidgetCtx};
use scd_paint::{
    AnimProperty, Animation, CubicBezier, Easing, Keyframe, Layer, LayerKind, LayerStyle, Paint,
    Rect, Repeat, Shadow,
};

use crate::i18n::text;
use crate::model::{MiniPlayerMode, MiniPlayerModel, QualityBadge, StatusLed};
use crate::scene::bezel_clickthrough::draw_clickthrough_bar;
use crate::scene::bezel_game::{draw_game_compact_bezel, draw_game_full_bezel};
use crate::scene::bezel_parts::{WinBtnTone, chip_width, push_chip, push_grip, push_win_btn};
use crate::scene::colors::DeckColors;
use crate::slots::{LayoutVariant, MiniPlayerLayout, SlotId};

pub(crate) fn draw_bezel(
    ctx: &mut WidgetCtx<'_>,
    layout: &MiniPlayerLayout,
    model: &MiniPlayerModel,
    dc: &DeckColors,
    is_macos: bool,
) {
    if model.click_through {
        draw_clickthrough_bar(ctx, layout, model, dc, is_macos);
        return;
    }

    match layout.variant {
        LayoutVariant::Normal => draw_normal_bezel(ctx, layout, model, dc),
        LayoutVariant::GameFull => draw_game_full_bezel(ctx, layout, model, dc),
        LayoutVariant::GameCompact => draw_game_compact_bezel(ctx, layout, model, dc),
    }
}

fn draw_normal_bezel(
    ctx: &mut WidgetCtx<'_>,
    layout: &MiniPlayerLayout,
    model: &MiniPlayerModel,
    dc: &DeckColors,
) {
    if let Some(led_slot) = layout.slot(SlotId::StatusLed) {
        push_status_led(ctx, led_slot.rect, model);
    }

    let mut chip_x = layout
        .rect(SlotId::QualityBadge)
        .map(|r| r.x)
        .unwrap_or(24.0);
    let chip_y = layout
        .rect(SlotId::QualityBadge)
        .map(|r| r.y)
        .unwrap_or(12.0);
    let chip_h = 16.0;

    if model.offline {
        let lbl = text(model.lang, "offline");
        let w = chip_width(&lbl);
        push_chip(
            ctx,
            "telemetry-offline",
            Rect::new(chip_x, chip_y, w, chip_h),
            &lbl,
            dc.danger_fg,
            dc.danger_bg,
            dc.danger_border,
        );
    } else if let Some(track) = &model.track {
        if let Some(q) = &track.quality
            && layout.slot(SlotId::QualityBadge).is_some()
        {
            let (lbl, fg, bg, border) = match q {
                QualityBadge::Accent(s) => {
                    (s.as_str(), dc.active_fg, dc.active_bg, dc.active_border)
                }
                QualityBadge::Neutral(s) => {
                    (s.as_str(), ctx.tokens.muted, dc.key_top, dc.key_border)
                }
                QualityBadge::Offline(s) => (
                    s.as_str(),
                    ctx.tokens.ok,
                    ctx.tokens.ok.with_alpha(0.16),
                    ctx.tokens.ok.with_alpha(0.36),
                ),
            };
            let w = chip_width(lbl);
            push_chip(
                ctx,
                SlotId::QualityBadge.as_str(),
                Rect::new(chip_x, chip_y, w, chip_h),
                lbl,
                fg,
                bg,
                border,
            );
            chip_x += w + 5.0;
        }
        if (track.rate - 1.0).abs() > 0.01 && layout.slot(SlotId::RateBadge).is_some() {
            let lbl = format_rate(track.rate);
            let w = chip_width(&lbl);
            push_chip(
                ctx,
                SlotId::RateBadge.as_str(),
                Rect::new(chip_x, chip_y, w, chip_h),
                &lbl,
                ctx.tokens.muted,
                dc.key_top,
                dc.key_border,
            );
            chip_x += w + 5.0;
        }
        if track.ab_loop.is_some() && layout.slot(SlotId::AbBadge).is_some() {
            let w = chip_width("A-B");
            push_chip(
                ctx,
                SlotId::AbBadge.as_str(),
                Rect::new(chip_x, chip_y, w, chip_h),
                "A-B",
                dc.active_fg,
                dc.active_bg,
                dc.active_border,
            );
        }
    }

    if let Some(grip) = layout.slot(SlotId::Grip) {
        push_grip(ctx, grip.rect, dc);
    }

    if let Some(slot) = layout.slot(SlotId::GameToggle) {
        let lbl = text(model.lang, "game_mode_enter");
        push_win_btn(
            ctx,
            dc,
            SlotId::GameToggle,
            slot.rect,
            6.0,
            UiIcon::Gamepad,
            13.0,
            &lbl,
            WinBtnTone::Highlighted,
        );
    }
    if let Some(slot) = layout.slot(SlotId::OpenMain) {
        let lbl = text(model.lang, "open_app");
        push_win_btn(
            ctx,
            dc,
            SlotId::OpenMain,
            slot.rect,
            6.0,
            UiIcon::OpenExternal,
            12.0,
            &lbl,
            WinBtnTone::Ghost,
        );
    }
    if let Some(slot) = layout.slot(SlotId::Close) {
        let lbl = text(model.lang, "close");
        push_win_btn(
            ctx,
            dc,
            SlotId::Close,
            slot.rect,
            6.0,
            UiIcon::Close,
            11.0,
            &lbl,
            WinBtnTone::Ghost,
        );
    }
}

fn push_status_led(ctx: &mut WidgetCtx<'_>, rect: Rect, model: &MiniPlayerModel) {
    let tokens = ctx.tokens;
    let (color, glow_color, pulse_ms) = match model.status_led() {
        StatusLed::Live => (tokens.ok, Some(tokens.ok.with_alpha(0.80)), Some(2200u64)),
        StatusLed::Loading => (
            tokens.warn,
            Some(tokens.warn.with_alpha(0.80)),
            Some(900u64),
        ),
        StatusLed::Offline => (tokens.bad, Some(tokens.bad.with_alpha(0.80)), None),
        StatusLed::Idle => (tokens.ink.with_alpha(0.26), None, None),
    };
    let mut style = LayerStyle::default();
    if let Some(gc) = glow_color
        && model.perf_mode != scd_settings::PerfMode::Light
    {
        style.shadows.push(Shadow::new(0.0, 0.0, 8.0, 0.0, gc));
    }
    let mut layer = Layer::new(
        SlotId::StatusLed.as_str(),
        LayerKind::Ellipse {
            rect,
            fill: Paint::Solid(color.into()),
            border: None,
        },
    )
    .with_style(style);

    if let Some(ms) = pulse_ms
        && model.mode == MiniPlayerMode::Normal
        && model.animations_allowed()
    {
        let ease = Easing::CubicBezier(CubicBezier::EASE_IN_OUT);
        layer.animations.push(Animation {
            property: AnimProperty::Opacity,
            duration: Duration::from_millis(ms),
            delay: Duration::ZERO,
            repeat: Repeat::Infinite,
            alternate: false,
            paused: false,
            keyframes: vec![
                Keyframe::float(0.0, 1.0, ease),
                Keyframe::float(0.5, 0.42, ease),
                Keyframe::float(1.0, 1.0, ease),
            ],
        });
    }
    ctx.scene.layers.push(layer);
}

fn format_rate(rate: f64) -> String {
    let rounded = (rate * 100.0).round() / 100.0;
    if (rounded - rounded.round()).abs() < 1e-3 {
        format!("{}x", rounded.round() as i64)
    } else if ((rounded * 10.0) - (rounded * 10.0).round()).abs() < 1e-3 {
        format!("{rounded:.1}x")
    } else {
        format!("{rounded:.2}x")
    }
}
