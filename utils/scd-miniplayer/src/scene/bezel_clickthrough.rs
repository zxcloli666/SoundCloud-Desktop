use scd_native_ui::{UiIcon, WidgetCtx, icon_layer};
use scd_paint::{Border, CornerRadii, FontWeight, Layer, LayerKind, Paint, Rect, TextAlign};

use crate::i18n::text;
use crate::model::{MiniPlayerModel, format_hotkey_caps};
use crate::scene::colors::DeckColors;
use crate::scene::style::mono_text;
use crate::slots::{MiniPlayerLayout, SlotId};

pub(crate) fn draw_clickthrough_bar(
    ctx: &mut WidgetCtx<'_>,
    layout: &MiniPlayerLayout,
    model: &MiniPlayerModel,
    dc: &DeckColors,
    is_macos: bool,
) {
    let badge_base = layout
        .rect(SlotId::ClickThroughBadge)
        .unwrap_or(Rect::new(10.0, 8.5, 114.0, 19.0));
    let badge_lbl = text(model.lang, "click_through");
    let badge_w = (badge_lbl.chars().count() as f32 * 6.6 + 32.0).clamp(112.0, 156.0);
    let badge_rect = Rect::new(badge_base.x, badge_base.y, badge_w, badge_base.height);

    ctx.scene.layers.push(Layer::new(
        SlotId::ClickThroughBadge.as_str(),
        LayerKind::RoundedRect {
            rect: badge_rect,
            radii: CornerRadii::uniform(5.0),
            fill: Paint::Solid(dc.ct_amber_bg.into()),
            border: Some(Border::solid(1.0, dc.ct_amber_border)),
        },
    ));
    ctx.scene.layers.push(icon_layer(
        "ct-badge-ic",
        Rect::new(badge_rect.x + 6.5, badge_rect.y + 4.0, 11.0, 11.0),
        UiIcon::ClickThrough,
        dc.ct_amber_fg,
    ));
    ctx.scene.layers.push(mono_text(
        "ct-badge-txt",
        &badge_lbl,
        Rect::new(
            badge_rect.x + 21.0,
            badge_rect.y,
            badge_rect.width - 23.0,
            badge_rect.height,
        ),
        9.0,
        FontWeight::BOLD,
        dc.ct_amber_fg,
        TextAlign::Left,
        0.45,
    ));

    let hint_area = layout
        .rect(SlotId::UnlockHint)
        .unwrap_or(Rect::new(136.0, 9.5, 186.0, 17.0));
    let caps = format_hotkey_caps(&model.click_through_hotkey, is_macos);
    let unlock_lbl = text(model.lang, "unlock");

    let mut cur_right = hint_area.right();
    for (idx, cap) in caps.iter().enumerate().rev() {
        let cap_w = (cap.chars().count() as f32 * 5.8 + 10.0).max(17.0);
        let cap_rect = Rect::new(cur_right - cap_w, hint_area.y, cap_w, 17.0);
        ctx.scene.layers.push(Layer::new(
            format!("ct-kbd-{idx}"),
            LayerKind::RoundedRect {
                rect: cap_rect,
                radii: CornerRadii::uniform(4.0),
                fill: Paint::Solid(dc.kbd_bg.into()),
                border: Some(Border::solid(1.0, dc.kbd_border)),
            },
        ));
        ctx.scene.layers.push(mono_text(
            format!("ct-kbd-txt-{idx}"),
            cap,
            cap_rect,
            9.0,
            FontWeight::BOLD,
            dc.kbd_fg,
            TextAlign::Center,
            0.0,
        ));
        cur_right = cap_rect.x - 2.5;
    }

    let avail = (cur_right - badge_rect.right() - 6.0).max(0.0);
    let lbl_w = (unlock_lbl.chars().count() as f32 * 5.8 + 6.0).min(avail);
    if lbl_w > 12.0 {
        let lbl_rect = Rect::new(cur_right - lbl_w - 2.0, hint_area.y, lbl_w, 17.0);
        ctx.scene.layers.push(scd_native_ui::text_layer(
            SlotId::UnlockHint.as_str(),
            &unlock_lbl,
            lbl_rect,
            9.5,
            FontWeight(550),
            ctx.tokens.ink.with_alpha(0.68),
            TextAlign::Right,
            ctx.tokens,
        ));
    }
}
