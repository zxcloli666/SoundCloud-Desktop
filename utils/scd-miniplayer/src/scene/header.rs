use std::time::Duration;

use scd_native_ui::{UiIcon, WidgetCtx, icon_layer, text_layer};
use scd_paint::{
    AccessibilityInfo, AccessibilityRole, AnimProperty, Animation, Border, ClipShape, Color,
    CornerRadii, CubicBezier, Easing, FontWeight, ImageFit, Keyframe, Layer, LayerKind, LayerStyle,
    Paint, Rect, Repeat, Shadow, TextAlign,
};

use crate::i18n::text;
use crate::model::{MiniPlayerModel, MiniTrack};
use crate::scene::colors::DeckColors;
use crate::scene::empty::draw_empty_header;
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
    draw_track_header(ctx, layout, model, track, dc, assets, row_opacity);
}

fn draw_track_header(
    ctx: &mut WidgetCtx<'_>,
    layout: &MiniPlayerLayout,
    model: &MiniPlayerModel,
    track: &MiniTrack,
    dc: &DeckColors,
    assets: HeaderAssets<'_>,
    row_opacity: f32,
) {
    let is_compact = layout.variant == LayoutVariant::GameCompact;
    if let Some(cover_slot) = layout.slot(SlotId::Cover) {
        let radius = if is_compact { 8.0 } else { 9.0 };
        let radii = cover_slot
            .style
            .radii
            .unwrap_or(CornerRadii::uniform(radius));
        let cover_rect = cover_slot.rect;
        let cover_style = LayerStyle {
            opacity: row_opacity * cover_slot.style.opacity.unwrap_or(1.0),
            shadows: if is_compact || model.click_through {
                Vec::new()
            } else {
                vec![Shadow::new(
                    0.0,
                    5.0,
                    12.0,
                    -2.0,
                    Color::BLACK.with_alpha(0.55),
                )]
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
                if !model.click_through && !is_compact {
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
                if !model.click_through && !is_compact {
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
            if !model.click_through && !is_compact {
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
        ctx.scene.layers.push(Layer::new(
            "cover-rim",
            LayerKind::RoundedRect {
                rect: Rect::new(
                    cover_rect.x + 0.5,
                    cover_rect.y + 0.5,
                    cover_rect.width - 1.0,
                    cover_rect.height - 1.0,
                ),
                radii: CornerRadii::uniform((radius - 0.5).max(0.0)),
                fill: Paint::None,
                border: Some(Border::solid(
                    1.0,
                    ctx.tokens.ink.with_alpha(border_alpha * row_opacity),
                )),
            },
        ));

        if !is_compact && let Some(vu_slot) = layout.slot(SlotId::VuMeter) {
            draw_vu_badge(ctx, vu_slot.rect, model, track.playing, dc, row_opacity);
        }
        if !model.click_through && !is_compact {
            ctx.maybe_focus_ring(SlotId::Cover.as_str(), cover_rect, radius);
        }
    }

    if let Some(title_slot) = layout.slot(SlotId::Title) {
        let size = title_slot
            .style
            .font_size
            .unwrap_or(if is_compact { 13.5 } else { 14.5 });
        let mut layer = text_layer(
            SlotId::Title.as_str(),
            &track.title,
            title_slot.rect,
            size,
            FontWeight(650),
            ctx.tokens.ink.with_alpha(0.96 * row_opacity),
            TextAlign::Left,
            ctx.tokens,
        );
        if let LayerKind::Text(ref mut t) = layer.kind {
            t.letter_spacing = -0.22;
        }
        ctx.scene.layers.push(layer);
    }

    if let Some(artist_slot) = layout.slot(SlotId::Artist) {
        let artist = if track.artist.is_empty() {
            text(model.lang, "app_name")
        } else {
            track.artist.clone()
        };
        let size = artist_slot
            .style
            .font_size
            .unwrap_or(if is_compact { 11.0 } else { 11.5 });
        ctx.scene.layers.push(text_layer(
            SlotId::Artist.as_str(),
            &artist,
            artist_slot.rect,
            size,
            FontWeight::MEDIUM,
            ctx.tokens.ink.with_alpha(0.56 * row_opacity),
            TextAlign::Left,
            ctx.tokens,
        ));
    }
}

fn draw_vu_badge(
    ctx: &mut WidgetCtx<'_>,
    rect: Rect,
    model: &MiniPlayerModel,
    playing: bool,
    dc: &DeckColors,
    row_opacity: f32,
) {
    ctx.scene.layers.push(
        Layer::new(
            SlotId::VuMeter.as_str(),
            LayerKind::RoundedRect {
                rect,
                radii: CornerRadii::uniform(4.0),
                fill: Paint::Solid(dc.vu_bg.into()),
                border: Some(Border::solid(1.0, dc.vu_border)),
            },
        )
        .with_style(LayerStyle {
            opacity: row_opacity,
            ..LayerStyle::default()
        }),
    );

    let animate = playing && model.animations_allowed() && !model.click_through;
    let bar_alpha = if playing { 1.0 } else { 0.65 } * row_opacity;
    let bars = [
        (3.5f32, 5.0f32, 680u64, 0.42f32),
        (7.5, 8.0, 540, 0.38),
        (11.5, 4.0, 760, 0.48),
    ];
    for (idx, (dx, bh, dur_ms, lo)) in bars.into_iter().enumerate() {
        let bar_rect = Rect::new(rect.x + dx, rect.bottom() - 2.0 - bh, 2.0, bh);
        let mut bar = Layer::new(
            format!("vu-bar-{idx}"),
            LayerKind::RoundedRect {
                rect: bar_rect,
                radii: CornerRadii::uniform(1.0),
                fill: Paint::Solid(ctx.tokens.accent.with_alpha(bar_alpha).into()),
                border: None,
            },
        );
        if animate {
            let ease = Easing::CubicBezier(CubicBezier::EASE_IN_OUT);
            bar.animations.push(Animation {
                property: AnimProperty::ScaleY,
                duration: Duration::from_millis(dur_ms),
                delay: Duration::ZERO,
                repeat: Repeat::Infinite,
                alternate: true,
                paused: false,
                keyframes: vec![
                    Keyframe::float(0.0, 1.0, ease),
                    Keyframe::float(1.0, lo, ease),
                ],
            });
        }
        ctx.scene.layers.push(bar);
    }
}
