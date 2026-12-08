use scd_native_ui::{UiIcon, WidgetCtx, icon_layer};
use scd_paint::{
    Border, CornerRadii, FontWeight, Layer, LayerKind, Paint, Palette, Rect, TextAlign,
};

use crate::i18n::text;
use crate::model::{MiniPlayerModel, QualityBadge};
use crate::scene::bezel_parts::{WinBtnTone, chip_width, push_chip, push_grip, push_win_btn};
use crate::scene::colors::DeckColors;
use crate::scene::style::mono_text;
use crate::slot_style::resolve_color_ref_or;
use crate::slots::{MiniPlayerLayout, SlotId};

pub(crate) fn draw_game_full_bezel(
    ctx: &mut WidgetCtx<'_>,
    layout: &MiniPlayerLayout,
    model: &MiniPlayerModel,
    dc: &DeckColors,
    pal: &Palette,
) {
    let next_x = draw_game_badges(ctx, layout, model, dc, pal);
    let cx = layout.chrome.chassis_rect.x;
    let cy = layout.chrome.chassis_rect.y;
    if let Some(track) = &model.track
        && let Some(QualityBadge::Accent(s)) = &track.quality
        && let Some(q_slot) = layout.slot(SlotId::QualityBadge)
        && next_x + 30.0 < cx + 162.0
    {
        let w = chip_width(s);
        push_chip(
            ctx,
            SlotId::QualityBadge.as_str(),
            Rect::new(next_x, cy + 12.0, w, 16.0),
            s,
            dc.active_fg,
            dc.active_bg,
            dc.active_border,
            Some(&q_slot.style),
            pal,
        );
    }

    if let Some(grip) = layout.slot(SlotId::Grip) {
        push_grip(ctx, grip.rect, &grip.style, dc, pal);
    }

    if let Some(slot) = layout.slot(SlotId::ClickThroughToggle) {
        let lbl = text(model.lang, "click_through_enable");
        push_win_btn(
            ctx,
            dc,
            pal,
            SlotId::ClickThroughToggle,
            slot.rect,
            6.0,
            UiIcon::ClickThrough,
            12.0,
            &lbl,
            WinBtnTone::Ghost,
            &slot.style,
        );
    }
    if let Some(slot) = layout.slot(SlotId::GameToggle) {
        let lbl = text(model.lang, "game_mode_exit");
        push_win_btn(
            ctx,
            dc,
            pal,
            SlotId::GameToggle,
            slot.rect,
            6.0,
            UiIcon::Gamepad,
            13.0,
            &lbl,
            WinBtnTone::Active,
            &slot.style,
        );
    }
    if let Some(slot) = layout.slot(SlotId::OpenMain) {
        let lbl = text(model.lang, "open_app");
        push_win_btn(
            ctx,
            dc,
            pal,
            SlotId::OpenMain,
            slot.rect,
            6.0,
            UiIcon::OpenExternal,
            12.0,
            &lbl,
            WinBtnTone::Ghost,
            &slot.style,
        );
    }
    if let Some(slot) = layout.slot(SlotId::Close) {
        let lbl = text(model.lang, "close");
        push_win_btn(
            ctx,
            dc,
            pal,
            SlotId::Close,
            slot.rect,
            6.0,
            UiIcon::Close,
            11.0,
            &lbl,
            WinBtnTone::Ghost,
            &slot.style,
        );
    }
}

pub(crate) fn draw_game_compact_bezel(
    ctx: &mut WidgetCtx<'_>,
    layout: &MiniPlayerLayout,
    model: &MiniPlayerModel,
    dc: &DeckColors,
    pal: &Palette,
) {
    let _ = draw_game_badges(ctx, layout, model, dc, pal);

    if let Some(slot) = layout.slot(SlotId::ClickThroughToggle) {
        let lbl = text(model.lang, "click_through_enable");
        push_win_btn(
            ctx,
            dc,
            pal,
            SlotId::ClickThroughToggle,
            slot.rect,
            5.0,
            UiIcon::ClickThrough,
            11.0,
            &lbl,
            WinBtnTone::Ghost,
            &slot.style,
        );
    }
    if let Some(slot) = layout.slot(SlotId::GameToggle) {
        let lbl = text(model.lang, "game_mode_exit");
        push_win_btn(
            ctx,
            dc,
            pal,
            SlotId::GameToggle,
            slot.rect,
            5.0,
            UiIcon::Gamepad,
            11.0,
            &lbl,
            WinBtnTone::Active,
            &slot.style,
        );
    }
    if let Some(slot) = layout.slot(SlotId::Close) {
        let lbl = text(model.lang, "close");
        push_win_btn(
            ctx,
            dc,
            pal,
            SlotId::Close,
            slot.rect,
            5.0,
            UiIcon::Close,
            10.0,
            &lbl,
            WinBtnTone::Ghost,
            &slot.style,
        );
    }
}

fn draw_game_badges(
    ctx: &mut WidgetCtx<'_>,
    layout: &MiniPlayerLayout,
    model: &MiniPlayerModel,
    dc: &DeckColors,
    pal: &Palette,
) -> f32 {
    let cx = layout.chrome.chassis_rect.x;
    let cy = layout.chrome.chassis_rect.y;
    let game_slot = layout.slot(SlotId::GameBadge);
    let base = game_slot
        .map(|s| s.rect)
        .unwrap_or(Rect::new(cx + 10.0, cy + 9.0, 54.0, 18.0));
    let mut pin_x = base.x;
    if let Some(slot) = game_slot {
        let game_lbl = text(model.lang, "game");
        let pill_w = (game_lbl.chars().count() as f32 * 6.4 + 28.0).clamp(50.0, 86.0);
        let pill_rect = Rect::new(base.x, base.y, pill_w, base.height);
        let fill = slot
            .style
            .fill
            .clone()
            .unwrap_or_else(|| Paint::Solid(ctx.tokens.accent.with_alpha(0.20).into()));
        let border = slot
            .style
            .border
            .clone()
            .or_else(|| Some(Border::solid(1.0, ctx.tokens.accent.with_alpha(0.46))));
        let fg = resolve_color_ref_or(slot.style.fg.as_ref(), pal, dc.active_fg);

        ctx.scene.layers.push(Layer::new(
            SlotId::GameBadge.as_str(),
            LayerKind::RoundedRect {
                rect: pill_rect,
                radii: slot.style.radii.unwrap_or(CornerRadii::uniform(5.0)),
                fill,
                border,
            },
        ));
        ctx.scene.layers.push(icon_layer(
            "game-badge-ic",
            Rect::new(pill_rect.x + 6.0, pill_rect.y + 3.5, 11.0, 11.0),
            UiIcon::Gamepad,
            fg,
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
            fg,
            TextAlign::Left,
            0.52,
        ));
        pin_x = pill_rect.right() + 6.0;
    }
    if layout.slot(SlotId::PinBadge).is_none() {
        return pin_x;
    }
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
