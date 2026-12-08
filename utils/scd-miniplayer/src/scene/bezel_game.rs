use scd_native_ui::{UiIcon, WidgetCtx, icon_layer};
use scd_paint::{Border, CornerRadii, FontWeight, Layer, LayerKind, Paint, Rect, TextAlign};

use crate::i18n::text;
use crate::model::{MiniPlayerModel, QualityBadge};
use crate::scene::bezel_parts::{WinBtnTone, chip_width, push_chip, push_grip, push_win_btn};
use crate::scene::colors::DeckColors;
use crate::scene::style::mono_text;
use crate::slots::{MiniPlayerLayout, SlotId};

pub(crate) fn draw_game_full_bezel(
    ctx: &mut WidgetCtx<'_>,
    layout: &MiniPlayerLayout,
    model: &MiniPlayerModel,
    dc: &DeckColors,
) {
    let next_x = draw_game_badges(ctx, layout, model, dc);
    if let Some(track) = &model.track
        && let Some(QualityBadge::Accent(s)) = &track.quality
        && next_x + 30.0 < 162.0
    {
        let w = chip_width(s);
        push_chip(
            ctx,
            SlotId::QualityBadge.as_str(),
            Rect::new(next_x, 12.0, w, 16.0),
            s,
            dc.active_fg,
            dc.active_bg,
            dc.active_border,
        );
    }

    if let Some(grip) = layout.slot(SlotId::Grip) {
        push_grip(ctx, grip.rect, dc);
    }

    if let Some(slot) = layout.slot(SlotId::ClickThroughToggle) {
        let lbl = text(model.lang, "click_through_enable");
        push_win_btn(
            ctx,
            dc,
            SlotId::ClickThroughToggle,
            slot.rect,
            6.0,
            UiIcon::ClickThrough,
            12.0,
            &lbl,
            WinBtnTone::Ghost,
        );
    }
    if let Some(slot) = layout.slot(SlotId::GameToggle) {
        let lbl = text(model.lang, "game_mode_exit");
        push_win_btn(
            ctx,
            dc,
            SlotId::GameToggle,
            slot.rect,
            6.0,
            UiIcon::Gamepad,
            13.0,
            &lbl,
            WinBtnTone::Active,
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

pub(crate) fn draw_game_compact_bezel(
    ctx: &mut WidgetCtx<'_>,
    layout: &MiniPlayerLayout,
    model: &MiniPlayerModel,
    dc: &DeckColors,
) {
    let _ = draw_game_badges(ctx, layout, model, dc);

    if let Some(slot) = layout.slot(SlotId::ClickThroughToggle) {
        let lbl = text(model.lang, "click_through_enable");
        push_win_btn(
            ctx,
            dc,
            SlotId::ClickThroughToggle,
            slot.rect,
            5.0,
            UiIcon::ClickThrough,
            11.0,
            &lbl,
            WinBtnTone::Ghost,
        );
    }
    if let Some(slot) = layout.slot(SlotId::GameToggle) {
        let lbl = text(model.lang, "game_mode_exit");
        push_win_btn(
            ctx,
            dc,
            SlotId::GameToggle,
            slot.rect,
            5.0,
            UiIcon::Gamepad,
            11.0,
            &lbl,
            WinBtnTone::Active,
        );
    }
    if let Some(slot) = layout.slot(SlotId::Close) {
        let lbl = text(model.lang, "close");
        push_win_btn(
            ctx,
            dc,
            SlotId::Close,
            slot.rect,
            5.0,
            UiIcon::Close,
            10.0,
            &lbl,
            WinBtnTone::Ghost,
        );
    }
}

fn draw_game_badges(
    ctx: &mut WidgetCtx<'_>,
    layout: &MiniPlayerLayout,
    model: &MiniPlayerModel,
    dc: &DeckColors,
) -> f32 {
    let base = layout
        .rect(SlotId::GameBadge)
        .unwrap_or(Rect::new(10.0, 9.0, 54.0, 18.0));
    let game_lbl = text(model.lang, "game");
    let pill_w = (game_lbl.chars().count() as f32 * 6.4 + 28.0).clamp(50.0, 86.0);
    let pill_rect = Rect::new(base.x, base.y, pill_w, base.height);

    ctx.scene.layers.push(Layer::new(
        SlotId::GameBadge.as_str(),
        LayerKind::RoundedRect {
            rect: pill_rect,
            radii: CornerRadii::uniform(5.0),
            fill: Paint::Solid(ctx.tokens.accent.with_alpha(0.20).into()),
            border: Some(Border::solid(1.0, ctx.tokens.accent.with_alpha(0.46))),
        },
    ));
    ctx.scene.layers.push(icon_layer(
        "game-badge-ic",
        Rect::new(pill_rect.x + 6.0, pill_rect.y + 3.5, 11.0, 11.0),
        UiIcon::Gamepad,
        dc.active_fg,
    ));
    ctx.scene.layers.push(mono_text(
        "game-badge-txt",
        &game_lbl,
        Rect::new(
            pill_rect.x + 20.0,
            pill_rect.y,
            pill_rect.width - 22.0,
            pill_rect.height,
        ),
        9.0,
        FontWeight::BOLD,
        dc.active_fg,
        TextAlign::Left,
        0.52,
    ));

    let pin_x = pill_rect.right() + 6.0;
    if model.on_top_available {
        let pin_lbl = text(model.lang, "pinned");
        let pin_w = (pin_lbl.chars().count() as f32 * 6.2 + 16.0).clamp(48.0, 96.0);
        let pin_color = ctx.tokens.ink.with_alpha(0.46);
        ctx.scene.layers.push(icon_layer(
            "pin-badge-ic",
            Rect::new(pin_x, base.y + 4.0, 10.0, 10.0),
            UiIcon::Pin,
            pin_color,
        ));
        ctx.scene.layers.push(mono_text(
            SlotId::PinBadge.as_str(),
            &pin_lbl,
            Rect::new(pin_x + 13.0, base.y, pin_w - 13.0, base.height),
            9.0,
            FontWeight::SEMIBOLD,
            pin_color,
            TextAlign::Left,
            0.36,
        ));
        pin_x + pin_w + 4.0
    } else {
        let warn_lbl = text(model.lang, "no_on_top");
        let warn_w = (warn_lbl.chars().count() as f32 * 6.2 + 26.0).clamp(72.0, 126.0);
        let warn_rect = Rect::new(pin_x, base.y, warn_w, base.height);
        ctx.scene.layers.push(Layer::new(
            SlotId::PinBadge.as_str(),
            LayerKind::RoundedRect {
                rect: warn_rect,
                radii: CornerRadii::uniform(5.0),
                fill: Paint::Solid(dc.ct_amber_bg.into()),
                border: Some(Border::solid(1.0, dc.ct_amber_border)),
            },
        ));
        ctx.scene.layers.push(icon_layer(
            "pin-warn-ic",
            Rect::new(warn_rect.x + 5.0, warn_rect.y + 4.0, 10.0, 10.0),
            UiIcon::Alert,
            dc.ct_amber_fg,
        ));
        ctx.scene.layers.push(mono_text(
            "pin-warn-txt",
            &warn_lbl,
            Rect::new(
                warn_rect.x + 18.0,
                warn_rect.y,
                warn_rect.width - 20.0,
                warn_rect.height,
            ),
            8.5,
            FontWeight::BOLD,
            dc.ct_amber_fg,
            TextAlign::Left,
            0.36,
        ));
        warn_rect.right() + 4.0
    }
}
