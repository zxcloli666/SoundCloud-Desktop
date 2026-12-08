use scd_native_ui::{UiIcon, WidgetCtx, icon_layer, text_layer};
use scd_paint::{
    AccessibilityInfo, AccessibilityRole, Border, ClipShape, CornerRadii, FontWeight, ImageFit,
    Layer, LayerKind, LayerStyle, Paint, Palette, Rect, StateOverride, TextAlign,
};

use crate::i18n::text;
use crate::model::MiniPlayerModel;
use crate::scene::colors::DeckColors;
use crate::scene::style::mono_text;
use crate::slot_style::resolve_color_ref_or;
use crate::slots::{MiniPlayerLayout, SlotId};

#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_up_next(
    ctx: &mut WidgetCtx<'_>,
    layout: &MiniPlayerLayout,
    model: &MiniPlayerModel,
    dc: &DeckColors,
    pal: &Palette,
    cover_key: Option<&str>,
    cover_is_svg: bool,
    opacity: f32,
) {
    let Some(slot) = layout.slot(SlotId::UpNext) else {
        return;
    };
    let rect = slot.rect;
    let ov = &slot.style;
    let light_perf = model.perf_mode == scd_settings::PerfMode::Light;
    let radii = ov.radii.unwrap_or(CornerRadii::uniform(8.0));
    let bg_fill = ov
        .fill
        .clone()
        .unwrap_or_else(|| Paint::Solid(dc.upnext_bg.into()));
    let bg_border = ov
        .border
        .clone()
        .or_else(|| Some(Border::solid(1.0, dc.upnext_border)));
    let kicker_color = resolve_color_ref_or(
        ov.secondary_fg.as_ref(),
        pal,
        ctx.tokens.ink.with_alpha(0.42),
    );
    let title_color = resolve_color_ref_or(ov.fg.as_ref(), pal, ctx.tokens.ink.with_alpha(0.86));
    let eff_op = opacity * ov.opacity.unwrap_or(1.0);

    let Some(up) = &model.up_next else {
        ctx.scene.layers.push(
            Layer::new(
                SlotId::UpNext.as_str(),
                LayerKind::RoundedRect {
                    rect,
                    radii,
                    fill: bg_fill,
                    border: bg_border,
                },
            )
            .with_style(LayerStyle {
                opacity: 0.60 * eff_op,
                ..LayerStyle::default()
            }),
        );
        let kicker = text(model.lang, "next_kicker");
        let empty = text(model.lang, "queue_empty");
        ctx.scene.layers.push(mono_text(
            "upnext-kicker",
            &kicker,
            Rect::new(rect.x + 9.0, rect.y + 4.0, rect.width - 18.0, 10.0),
            8.5,
            FontWeight::BOLD,
            kicker_color.with_alpha(0.60 * eff_op),
            TextAlign::Left,
            0.68,
        ));
        ctx.scene.layers.push(text_layer(
            "upnext-name",
            &empty,
            Rect::new(rect.x + 9.0, rect.y + 15.0, rect.width - 18.0, 13.0),
            11.0,
            FontWeight(550),
            title_color.with_alpha(0.70 * 0.60 * eff_op),
            TextAlign::Left,
            ctx.tokens,
        ));
        return;
    };

    let kicker = text(
        model.lang,
        if up.is_loop {
            "loop_kicker"
        } else {
            "next_kicker"
        },
    );
    let line = if up.artist.is_empty() {
        up.title.clone()
    } else {
        format!("{} · {}", up.title, up.artist)
    };

    let mut bg = Layer::new(
        SlotId::UpNext.as_str(),
        LayerKind::RoundedRect {
            rect,
            radii,
            fill: bg_fill,
            border: bg_border,
        },
    )
    .with_style(LayerStyle {
        opacity: eff_op,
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
    });
    if !model.click_through {
        bg = bg.with_interactive(AccessibilityInfo::new(
            AccessibilityRole::Button,
            format!("{kicker}: {line}"),
        ));
        bg.hover_style = Some(ov.hover.clone().unwrap_or_else(|| StateOverride {
            fill: Some(Paint::Solid(dc.upnext_hover.into())),
            ..StateOverride::default()
        }));
        bg.pressed_style = Some(ov.pressed.clone().unwrap_or_else(|| StateOverride {
            scale: Some(0.99),
            ..StateOverride::default()
        }));
    }
    ctx.scene.layers.push(bg);

    let thumb = Rect::new(rect.x + 5.0, rect.y + 5.0, 22.0, 22.0);
    let thumb_radii = CornerRadii::uniform(5.0);
    if let Some(key) = cover_key {
        if cover_is_svg {
            ctx.scene.layers.push(
                Layer::new(
                    "upnext-thumb",
                    LayerKind::Svg {
                        rect: thumb,
                        key: key.to_owned(),
                        tint: None,
                        fit: ImageFit::Cover,
                    },
                )
                .with_style(LayerStyle {
                    opacity: eff_op,
                    clip: Some(ClipShape::RoundedRect {
                        rect: thumb,
                        radii: thumb_radii,
                    }),
                    ..LayerStyle::default()
                }),
            );
        } else {
            ctx.scene.layers.push(
                Layer::new(
                    "upnext-thumb",
                    LayerKind::Image {
                        rect: thumb,
                        key: key.to_owned(),
                        fit: ImageFit::Cover,
                        radii: thumb_radii,
                    },
                )
                .with_style(LayerStyle {
                    opacity: eff_op,
                    ..LayerStyle::default()
                }),
            );
        }
    } else {
        ctx.scene.layers.push(Layer::new(
            "upnext-thumb-ph",
            LayerKind::RoundedRect {
                rect: thumb,
                radii: thumb_radii,
                fill: Paint::Solid(ctx.tokens.pill_bg.with_alpha(eff_op).into()),
                border: None,
            },
        ));
        ctx.scene.layers.push(icon_layer(
            "upnext-thumb-ic",
            Rect::new(thumb.x + 5.5, thumb.y + 5.5, 11.0, 11.0),
            UiIcon::Wave,
            ctx.tokens.muted.with_alpha(eff_op),
        ));
    }
    ctx.scene.layers.push(Layer::new(
        "upnext-thumb-rim",
        LayerKind::RoundedRect {
            rect: Rect::new(
                thumb.x + 0.5,
                thumb.y + 0.5,
                thumb.width - 1.0,
                thumb.height - 1.0,
            ),
            radii: CornerRadii::uniform(4.5),
            fill: Paint::None,
            border: Some(Border::solid(1.0, ctx.tokens.ink.with_alpha(0.16 * eff_op))),
        },
    ));

    let text_x = thumb.right() + 7.0;
    let chev_x = rect.right() - 8.0 - 13.0;
    let text_w = (chev_x - text_x - 4.0).max(20.0);
    ctx.scene.layers.push(mono_text(
        "upnext-kicker",
        &kicker,
        Rect::new(text_x, rect.y + 4.0, text_w, 10.0),
        8.5,
        FontWeight::BOLD,
        kicker_color.with_alpha(eff_op),
        TextAlign::Left,
        0.68,
    ));
    ctx.scene.layers.push(text_layer(
        "upnext-name",
        &line,
        Rect::new(text_x, rect.y + 15.0, text_w, 13.0),
        ov.font_size.unwrap_or(11.0),
        FontWeight(ov.font_weight.unwrap_or(550)),
        title_color.with_alpha(eff_op),
        TextAlign::Left,
        ctx.tokens,
    ));
    ctx.scene.layers.push(icon_layer(
        "upnext-chev",
        Rect::new(chev_x, rect.y + (rect.height - 13.0) * 0.5, 13.0, 13.0),
        UiIcon::ChevronRight,
        kicker_color.with_alpha(eff_op),
    ));
    if !model.click_through {
        ctx.maybe_focus_ring(SlotId::UpNext.as_str(), rect, radii.top_left);
    }
}
