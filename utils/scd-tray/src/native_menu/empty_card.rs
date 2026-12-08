use scd_native_ui::{PillButtonSpec, UiIcon, WidgetCtx, icon_layer, pill_button, t, text_layer};
use scd_paint::{Border, CornerRadii, Layer, LayerKind, Paint, Rect, TextAlign};

use crate::native_menu::actions::NativeMenuModel;

pub const EMPTY_CARD_HEIGHT: f32 = 56.0;

pub(crate) fn draw_empty_card(
    ctx: &mut WidgetCtx<'_>,
    model: &NativeMenuModel,
    width: f32,
    y: f32,
    signed_out: bool,
) {
    let tokens = ctx.tokens;
    let card = Rect::new(10.0, y, width - 20.0, EMPTY_CARD_HEIGHT);
    ctx.scene.layers.push(Layer::new(
        "np-empty-card",
        LayerKind::RoundedRect {
            rect: card,
            radii: CornerRadii::uniform(tokens.radii.card),
            fill: Paint::Solid(tokens.card_bg.into()),
            border: Some(Border::solid(1.0, tokens.card_border)),
        },
    ));

    let icon_box = Rect::new(card.x + 11.0, card.y + 11.0, 34.0, 34.0);
    ctx.scene.layers.push(Layer::new(
        "np-empty-ic-bg",
        LayerKind::RoundedRect {
            rect: icon_box,
            radii: CornerRadii::uniform(9.0),
            fill: Paint::Solid(tokens.pill_bg.into()),
            border: None,
        },
    ));
    ctx.scene.layers.push(icon_layer(
        "np-empty-ic",
        Rect::new(icon_box.x + 9.5, icon_box.y + 9.5, 15.0, 15.0),
        if signed_out {
            UiIcon::Music
        } else {
            UiIcon::Sparkles
        },
        tokens.muted,
    ));

    let btn_label = if signed_out {
        t(model.lang, "tray.sign_in")
    } else {
        t(model.lang, "tray.my_wave")
    };
    let btn_w = (btn_label.chars().count() as f32 * 6.8 + 22.0).clamp(64.0, 118.0);
    let btn_x = card.x + card.width - 11.0 - btn_w;
    let btn_rect = Rect::new(btn_x, card.y + (card.height - 24.0) * 0.5, btn_w, 24.0);

    let text_x = icon_box.x + icon_box.width + 10.0;
    let text_w = (btn_x - text_x - 8.0).max(40.0);
    if signed_out {
        let title = t(model.lang, "tray.sign_in_prompt");
        let sub = t(model.lang, "tray.sign_in_sub");
        ctx.scene.layers.push(text_layer(
            "np-empty-title",
            title,
            Rect::new(text_x, card.y + 12.0, text_w, 16.0),
            12.5,
            tokens.weights.semibold,
            tokens.text,
            TextAlign::Left,
            tokens,
        ));
        ctx.scene.layers.push(text_layer(
            "np-empty-sub",
            sub,
            Rect::new(text_x, card.y + 30.0, text_w, 14.0),
            11.0,
            tokens.weights.body,
            tokens.muted,
            TextAlign::Left,
            tokens,
        ));
    } else {
        let title = t(model.lang, "tray.nothing_playing");
        ctx.scene.layers.push(text_layer(
            "np-empty-title",
            title,
            Rect::new(text_x, card.y + 18.0, text_w, 20.0),
            12.5,
            tokens.weights.semibold,
            tokens.text,
            TextAlign::Left,
            tokens,
        ));
    }

    pill_button(
        ctx,
        PillButtonSpec {
            id: if signed_out {
                "np-sign-in"
            } else {
                "np-my-wave"
            },
            rect: btn_rect,
            label: &btn_label,
            a11y_name: &btn_label,
            bg: Some(tokens.accent),
            fg: Some(tokens.accent_contrast),
            border: None,
            font_size: 11.5,
        },
    );
}
