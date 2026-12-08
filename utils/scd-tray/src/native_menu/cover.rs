use scd_native_ui::{UiIcon, WidgetCtx, icon_layer};
use scd_paint::{Color, CornerRadii, ImageFit, Layer, LayerKind, LayerStyle, Paint, Rect, Shadow};

pub(crate) fn draw_cover(
    ctx: &mut WidgetCtx<'_>,
    cover_rect: Rect,
    playing: bool,
    cover_image_key: Option<&str>,
    cover_is_svg: bool,
) {
    let tokens = ctx.tokens;
    let cover_radii = CornerRadii::uniform(tokens.radii.cover);
    let cover_style = LayerStyle {
        shadows: vec![Shadow::new(0.0, 4.0, 12.0, 0.0, tokens.cover_shadow)],
        ..LayerStyle::default()
    };
    if let Some(key) = cover_image_key {
        if cover_is_svg {
            ctx.scene.layers.push(
                Layer::new(
                    "np-cover-bg",
                    LayerKind::RoundedRect {
                        rect: cover_rect,
                        radii: cover_radii,
                        fill: Paint::Solid(tokens.pill_bg.into()),
                        border: None,
                    },
                )
                .with_style(cover_style),
            );
            let mut svg = Layer::new(
                "np-cover",
                LayerKind::Svg {
                    rect: cover_rect,
                    key: key.to_owned(),
                    tint: None,
                    fit: ImageFit::Cover,
                },
            );
            svg.style.clip = Some(scd_paint::ClipShape::RoundedRect {
                rect: cover_rect,
                radii: cover_radii,
            });
            ctx.scene.layers.push(svg);
        } else {
            ctx.scene.layers.push(
                Layer::new(
                    "np-cover",
                    LayerKind::Image {
                        rect: cover_rect,
                        key: key.to_owned(),
                        fit: ImageFit::Cover,
                        radii: cover_radii,
                    },
                )
                .with_style(cover_style),
            );
        }
    } else {
        ctx.scene.layers.push(
            Layer::new(
                "np-cover-ph",
                LayerKind::RoundedRect {
                    rect: cover_rect,
                    radii: cover_radii,
                    fill: Paint::Solid(tokens.pill_bg.into()),
                    border: None,
                },
            )
            .with_style(cover_style),
        );
        ctx.scene.layers.push(icon_layer(
            "np-cover-ph-ic",
            Rect::new(cover_rect.x + 13.0, cover_rect.y + 13.0, 16.0, 16.0),
            UiIcon::Music,
            tokens.muted,
        ));
    }

    if playing {
        let eq = Rect::new(
            cover_rect.x + cover_rect.width - 19.0,
            cover_rect.y + cover_rect.height - 14.0,
            15.0,
            10.0,
        );
        ctx.scene.layers.push(Layer::new(
            "np-eq-bg",
            LayerKind::RoundedRect {
                rect: eq,
                radii: CornerRadii::uniform(3.0),
                fill: Paint::Solid(tokens.eq_bg.into()),
                border: None,
            },
        ));
        for (idx, (dx, bh)) in [(3.0, 4.0), (6.5, 7.0), (10.0, 5.0)]
            .into_iter()
            .enumerate()
        {
            ctx.scene.layers.push(Layer::new(
                format!("np-eq-{idx}"),
                LayerKind::RoundedRect {
                    rect: Rect::new(eq.x + dx, eq.y + eq.height - 2.0 - bh, 2.0, bh),
                    radii: CornerRadii::uniform(1.0),
                    fill: Paint::Solid(Color::WHITE.into()),
                    border: None,
                },
            ));
        }
    }
}
