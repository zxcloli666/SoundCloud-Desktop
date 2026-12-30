use scd_native_ui::{UiIcon, WidgetCtx, icon_layer, text_layer};
use scd_paint::{
    AccessibilityInfo, AccessibilityRole, Border, ClipShape, Color, CornerRadii, FontWeight,
    ImageFit, Layer, LayerKind, LayerStyle, Paint, Palette, Rect, Shadow, TextAlign,
};

use crate::i18n::text;
use crate::model::{MiniPlayerModel, MiniTrack};
use crate::scene::colors::DeckColors;
use crate::scene::empty::draw_empty_header;
use crate::scene::vu::draw_vu_badge;
use crate::slot_style::resolve_color_ref_or;
use crate::slots::{LayoutVariant, MiniPlayerLayout, SlotId};

pub(crate) struct HeaderAssets<'a> {
    pub cover_key: Option<&'a str>,
    pub cover_is_svg: bool,
}

pub(crate) fn draw_header(
    ctx: &mut WidgetCtx<'_>,
    layout: &MiniPlayerLayout,
    model: &MiniPlayerModel,
    dc: &DeckColors,
    pal: &Palette,
    assets: HeaderAssets<'_>,
) {
    let row_opacity = if model.click_through { 0.66 } else { 1.0 };
    if !model.logged_in || model.track.is_none() {
        draw_empty_header(ctx, layout, model, dc, row_opacity);
        return;
    }
    let Some(track) = &model.track else {
        return;
    };
    draw_track_header(ctx, layout, model, track, dc, pal, assets, row_opacity);
}

#[allow(clippy::too_many_arguments)]
fn draw_track_header(
    ctx: &mut WidgetCtx<'_>,
    layout: &MiniPlayerLayout,
    model: &MiniPlayerModel,
    track: &MiniTrack,
    dc: &DeckColors,
    pal: &Palette,
    assets: HeaderAssets<'_>,
    row_opacity: f32,
) {
    let is_compact = layout.variant == LayoutVariant::GameCompact;
    let light_perf = model.perf_mode == scd_settings::PerfMode::Light;
    if let Some(cover_slot) = layout.slot(SlotId::Cover) {
        let radius = if is_compact { 8.0 } else { 9.0 };
        let radii = cover_slot
            .style
            .radii
            .unwrap_or(CornerRadii::uniform(radius));
        let cover_rect = cover_slot.rect;
        let shadows = if light_perf || is_compact || model.click_through {
            Vec::new()
        } else if !cover_slot.style.shadows.is_empty() {
            cover_slot.style.shadows.clone()
        } else {
            vec![Shadow::new(
                0.0,
                5.0,
                12.0,
                -2.0,
                Color::BLACK.with_alpha(0.55),
            )]
        };
        let cover_style = LayerStyle {
            opacity: row_opacity * cover_slot.style.opacity.unwrap_or(1.0),
            shadows,
            glows: if light_perf {
                Vec::new()
            } else {
                cover_slot.style.glows.clone()
            },
            ..LayerStyle::default()
        };

        if let Some(key) = assets.cover_key {
            if assets.cover_is_svg {
                ctx.scene.layers.push(
                    Layer::new(
                        "cover-bg",
                        LayerKind::RoundedRect {
                            rect: cover_rect,
                            radii,
                            fill: Paint::Solid(ctx.tokens.pill_bg.into()),
                            border: None,
                        },
                    )
                    .with_style(cover_style.clone()),
                );
                let mut svg = Layer::new(
                    SlotId::Cover.as_str(),
                    LayerKind::Svg {
                        rect: cover_rect,
                        key: key.to_owned(),
                        tint: None,
                        fit: ImageFit::Cover,
                    },
                )
                .with_style(LayerStyle {
                    opacity: cover_style.opacity,
                    clip: Some(ClipShape::RoundedRect {
                        rect: cover_rect,
                        radii,
                    }),
                    ..LayerStyle::default()
                });
                if !model.click_through {
                    svg = svg.with_interactive(AccessibilityInfo::new(
                        AccessibilityRole::Button,
                        text(model.lang, "open_app"),
                    ));
                }
                ctx.scene.layers.push(svg);
            } else {
                let mut img = Layer::new(
                    SlotId::Cover.as_str(),
                    LayerKind::Image {
                        rect: cover_rect,
                        key: key.to_owned(),
                        fit: ImageFit::Cover,
                        radii,
                    },
                )
                .with_style(cover_style);
                if !model.click_through {
                    img = img.with_interactive(AccessibilityInfo::new(
                        AccessibilityRole::Button,
                        text(model.lang, "open_app"),
                    ));
                }
                ctx.scene.layers.push(img);
            }
        } else {
            let mut ph = Layer::new(
                SlotId::Cover.as_str(),
                LayerKind::RoundedRect {
                    rect: cover_rect,
                    radii,
                    fill: Paint::Solid(dc.bay_bg.into()),
                    border: None,
                },
            )
            .with_style(cover_style);
            if !model.click_through {
                ph = ph.with_interactive(AccessibilityInfo::new(
                    AccessibilityRole::Button,
                    text(model.lang, "open_app"),
                ));
            }
            ctx.scene.layers.push(ph);
            let ic_size = if is_compact { 18.0 } else { 20.0 };
            ctx.scene.layers.push(icon_layer(
                "cover-ph-ic",
                Rect::new(
                    cover_rect.x + (cover_rect.width - ic_size) * 0.5,
                    cover_rect.y + (cover_rect.height - ic_size) * 0.5,
                    ic_size,
                    ic_size,
                ),
                UiIcon::Wave,
                ctx.tokens.muted.with_alpha(row_opacity),
            ));
        }

        let border_alpha = if model.click_through { 0.14 } else { 0.18 };
        let rim_border = cover_slot.style.border.clone().unwrap_or_else(|| {
            Border::solid(1.0, ctx.tokens.ink.with_alpha(border_alpha * row_opacity))
        });
        let half = rim_border.width * 0.5;
        ctx.scene.layers.push(Layer::new(
            "cover-rim",
            LayerKind::RoundedRect {
                rect: Rect::new(
                    cover_rect.x + half,
                    cover_rect.y + half,
                    (cover_rect.width - rim_border.width).max(0.0),
                    (cover_rect.height - rim_border.width).max(0.0),
                ),
                radii: CornerRadii::uniform((radii.top_left - half).max(0.0)),
                fill: Paint::None,
                border: Some(rim_border),
            },
        ));

        if !is_compact && let Some(vu_slot) = layout.slot(SlotId::VuMeter) {
            draw_vu_badge(
                ctx,
                vu_slot.rect,
                &vu_slot.style,
                model,
                track.playing,
                dc,
                pal,
                row_opacity,
            );
        }
        if !model.click_through && !is_compact {
            ctx.maybe_focus_ring(SlotId::Cover.as_str(), cover_rect, radii.top_left);
        }
    }

    if let Some(title_slot) = layout.slot(SlotId::Title) {
        let size = title_slot
            .style
            .font_size
            .unwrap_or(if is_compact { 13.5 } else { 14.5 });
        let fg = resolve_color_ref_or(
            title_slot.style.fg.as_ref(),
            pal,
            ctx.tokens.ink.with_alpha(0.96),
        );
        let mut layer = text_layer(
            SlotId::Title.as_str(),
            &track.title,
            title_slot.rect,
            size,
            FontWeight(title_slot.style.font_weight.unwrap_or(650)),
            fg.with_alpha(row_opacity * title_slot.style.opacity.unwrap_or(1.0)),
            TextAlign::Left,
            ctx.tokens,
        );
        if let LayerKind::Text(ref mut t) = layer.kind {
            t.letter_spacing = title_slot.style.letter_spacing.unwrap_or(-0.22);
        }
        ctx.scene.layers.push(layer);
    }

    if let Some(artist_slot) = layout.slot(SlotId::Artist) {
        let karaoke_line = model
            .karaoke_enabled
            .then_some(model.lyric_line.as_deref())
            .flatten()
            .filter(|line| !line.trim().is_empty());
        let (subtitle, fg, weight) = if let Some(line) = karaoke_line {
            (
                line.to_owned(),
                ctx.tokens.accent,
                FontWeight(artist_slot.style.font_weight.unwrap_or(600)),
            )
        } else {
            let artist = if track.artist.is_empty() {
                text(model.lang, "app_name")
            } else {
                track.artist.clone()
            };
            (
                artist,
                resolve_color_ref_or(
                    artist_slot.style.fg.as_ref(),
                    pal,
                    ctx.tokens.ink.with_alpha(0.56),
                ),
                FontWeight(artist_slot.style.font_weight.unwrap_or(500)),
            )
        };
        let size = artist_slot
            .style
            .font_size
            .unwrap_or(if is_compact { 11.0 } else { 11.5 });
        let mut layer = text_layer(
            SlotId::Artist.as_str(),
            &subtitle,
            artist_slot.rect,
            size,
            weight,
            fg.with_alpha(row_opacity * artist_slot.style.opacity.unwrap_or(1.0)),
            TextAlign::Left,
            ctx.tokens,
        );
        if let LayerKind::Text(ref mut t) = layer.kind
            && let Some(ls) = artist_slot.style.letter_spacing
        {
            t.letter_spacing = ls;
        }
        ctx.scene.layers.push(layer);
    }
}
