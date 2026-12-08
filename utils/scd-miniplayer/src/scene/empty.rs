use scd_native_ui::{UiIcon, WidgetCtx, icon_layer, text_layer};
use scd_paint::{
    AccessibilityInfo, AccessibilityRole, Border, Color, CornerRadii, FontWeight, Layer, LayerKind,
    Paint, Rect, StateOverride, TextAlign,
};

use crate::i18n::text;
use crate::model::MiniPlayerModel;
use crate::scene::colors::DeckColors;
use crate::slots::{LayoutVariant, MiniPlayerLayout, SlotId};

pub(crate) fn draw_empty_header(
    ctx: &mut WidgetCtx<'_>,
    layout: &MiniPlayerLayout,
    model: &MiniPlayerModel,
    dc: &DeckColors,
    row_opacity: f32,
) {
    let is_compact = layout.variant == LayoutVariant::GameCompact;
    let (title_key, hint_key) = if !model.logged_in {
        ("signed_out", "signed_out_hint")
    } else {
        ("nothing_playing", "nothing_playing_hint")
    };
    let title_str = text(model.lang, title_key);
    let hint_str = text(model.lang, hint_key);

    let left_x = layout
        .rect(SlotId::Cover)
        .map(|r| r.x)
        .unwrap_or(if is_compact { 10.0 } else { 12.0 });
    let right_limit = if model.click_through {
        layout.chrome.chassis_rect.right() - 12.0
    } else {
        layout
            .rect(SlotId::EmptyWave)
            .map(|r| r.x - 8.0)
            .unwrap_or(184.0)
    };
    let meta_w = (right_limit - left_x).max(60.0);
    let title_y = layout.rect(SlotId::Title).map(|r| r.y).unwrap_or(45.0);
    let artist_y = layout.rect(SlotId::Artist).map(|r| r.y).unwrap_or(65.0);

    ctx.scene.layers.push(text_layer(
        SlotId::Title.as_str(),
        &title_str,
        Rect::new(left_x, title_y, meta_w, 18.0),
        if is_compact { 13.0 } else { 14.0 },
        FontWeight(650),
        ctx.tokens.ink.with_alpha(0.94 * row_opacity),
        TextAlign::Left,
        ctx.tokens,
    ));
    ctx.scene.layers.push(text_layer(
        SlotId::Artist.as_str(),
        &hint_str,
        Rect::new(left_x, artist_y, meta_w, 15.0),
        if is_compact { 10.5 } else { 11.5 },
        FontWeight::MEDIUM,
        ctx.tokens.ink.with_alpha(0.54 * row_opacity),
        TextAlign::Left,
        ctx.tokens,
    ));

    if model.click_through {
        return;
    }

    if model.logged_in
        && let Some(wave_slot) = layout.slot(SlotId::EmptyWave)
    {
        let lbl = text(model.lang, "play_wave");
        push_cta_btn(
            ctx,
            dc,
            SlotId::EmptyWave,
            wave_slot.rect,
            &lbl,
            Some(UiIcon::Wave),
            true,
        );
    }
    if let Some(open_slot) = layout.slot(SlotId::EmptyOpen) {
        let lbl = text(model.lang, "open_app");
        push_cta_btn(
            ctx,
            dc,
            SlotId::EmptyOpen,
            open_slot.rect,
            &lbl,
            None,
            false,
        );
    }
}

fn push_cta_btn(
    ctx: &mut WidgetCtx<'_>,
    dc: &DeckColors,
    id: SlotId,
    rect: Rect,
    label: &str,
    icon: Option<UiIcon>,
    primary: bool,
) {
    let radius = 8.0;
    let (fill, border, fg) = if primary {
        (
            Paint::Solid(ctx.tokens.accent.into()),
            Some(Border::solid(1.0, Color::WHITE.with_alpha(0.20))),
            ctx.tokens.accent_contrast,
        )
    } else {
        (
            Paint::Solid(dc.key_top.into()),
            Some(Border::solid(1.0, dc.key_border)),
            ctx.tokens.text,
        )
    };
    let mut layer = Layer::new(
        id.as_str(),
        LayerKind::RoundedRect {
            rect,
            radii: CornerRadii::uniform(radius),
            fill,
            border,
        },
    )
    .with_interactive(AccessibilityInfo::new(AccessibilityRole::Button, label));
    layer.hover_style = Some(StateOverride {
        fill: Some(Paint::Solid(
            if primary {
                ctx.tokens.accent_hi
            } else {
                dc.key_hover
            }
            .into(),
        )),
        ..StateOverride::default()
    });
    layer.pressed_style = Some(StateOverride {
        scale: Some(0.96),
        ..StateOverride::default()
    });
    ctx.scene.layers.push(layer);

    let text_rect = if let Some(ic) = icon {
        let ic_s = 12.0;
        ctx.scene.layers.push(icon_layer(
            format!("{}-ic", id.as_str()),
            Rect::new(
                rect.x + 8.0,
                rect.y + (rect.height - ic_s) * 0.5,
                ic_s,
                ic_s,
            ),
            ic,
            fg,
        ));
        Rect::new(
            rect.x + 22.0,
            rect.y,
            (rect.width - 28.0).max(12.0),
            rect.height,
        )
    } else {
        Rect::new(
            rect.x + 6.0,
            rect.y,
            (rect.width - 12.0).max(12.0),
            rect.height,
        )
    };

    ctx.scene.layers.push(text_layer(
        format!("{}-txt", id.as_str()),
        label,
        text_rect,
        11.0,
        FontWeight::SEMIBOLD,
        fg,
        TextAlign::Center,
        ctx.tokens,
    ));
    ctx.maybe_focus_ring(id.as_str(), rect, radius);
}
