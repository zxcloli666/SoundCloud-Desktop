use crate::common;

use std::time::Duration;

use image::ImageFormat;
use scd_paint::{
    Border, Color, ColorRef, ColorRole, CornerRadii, FontWeight, ImageFill, ImageFit,
    InteractionState, Layer, LayerKind, LayerStyle, Paint, Palette, Rect, Scene, Shadow, TextAlign,
    TextLayer, TextOverflow, Transform2D,
};

#[test]
fn golden_images_and_svg() {
    let mut renderer = common::bundled_renderer();
    let cover = common::make_cover_rgba(128);
    let png_bytes = common::encode_image_bytes(&cover, ImageFormat::Png);
    let jpg_bytes = common::encode_image_bytes(&cover, ImageFormat::Jpeg);
    let webp_bytes = common::encode_image_bytes(&cover, ImageFormat::WebP);
    renderer
        .cache()
        .insert_encoded("cov-png", &png_bytes)
        .unwrap();
    renderer
        .cache()
        .insert_encoded("cov-jpg", &jpg_bytes)
        .unwrap();
    renderer
        .cache()
        .insert_encoded("cov-webp", &webp_bytes)
        .unwrap();
    renderer
        .cache()
        .insert_svg("play", common::ICON_PLAY_SVG)
        .unwrap();
    renderer
        .cache()
        .insert_svg("star", common::STICKER_STAR_SVG)
        .unwrap();

    let palette = Palette::default();
    let mut scene = Scene::new(320.0, 160.0, 2.0);
    scene.background = Some(ColorRef::hex("#16161d").unwrap());

    scene.layers.push(Layer::new(
        "img-png",
        LayerKind::Image {
            rect: Rect::new(16.0, 18.0, 56.0, 56.0),
            key: "cov-png".into(),
            fit: ImageFit::Cover,
            radii: CornerRadii::uniform(10.0),
        },
    ));
    scene.layers.push(Layer::new(
        "img-jpg",
        LayerKind::Image {
            rect: Rect::new(88.0, 18.0, 56.0, 56.0),
            key: "cov-jpg".into(),
            fit: ImageFit::Contain,
            radii: CornerRadii::uniform(10.0),
        },
    ));
    scene.layers.push(Layer::new(
        "img-webp-fill",
        LayerKind::RoundedRect {
            rect: Rect::new(160.0, 18.0, 56.0, 56.0),
            radii: CornerRadii::uniform(28.0),
            fill: Paint::Image(ImageFill {
                key: "cov-webp".into(),
                fit: ImageFit::Cover,
                opacity: 0.92,
            }),
            border: Some(Border::solid(1.5, Color::rgba(255, 255, 255, 90))),
        },
    ));
    scene.layers.push(Layer::new(
        "svg-tinted",
        LayerKind::Svg {
            rect: Rect::new(236.0, 24.0, 44.0, 44.0),
            key: "play".into(),
            tint: Some(ColorRef::role(ColorRole::Accent)),
            fit: ImageFit::Contain,
        },
    ));
    scene.layers.push(
        Layer::new(
            "svg-sticker",
            LayerKind::Svg {
                rect: Rect::new(124.0, 92.0, 54.0, 54.0),
                key: "star".into(),
                tint: None,
                fit: ImageFit::Contain,
            },
        )
        .with_style(LayerStyle {
            shadows: vec![Shadow::new(
                0.0,
                5.0,
                8.0,
                0.0,
                Color::rgba(236, 72, 153, 160),
            )],
            transform: Transform2D {
                rotate_deg: -12.0,
                ..Transform2D::IDENTITY
            },
            ..LayerStyle::default()
        }),
    );

    let png = renderer
        .render_to_png(
            &scene,
            &palette,
            Duration::ZERO,
            &InteractionState::default(),
        )
        .unwrap();
    common::assert_golden("images_svg", &png, 3, 0.005);
}

#[test]
fn golden_text_cjk_emoji() {
    let mut renderer = common::bundled_renderer();
    let palette = Palette::default();
    let mut scene = Scene::new(360.0, 190.0, 2.0);
    scene.background = Some(ColorRef::hex("#14141c").unwrap());

    let mut title = TextLayer::new(
        "Nightcall - Kavinsky (Extended Synthwave Mix)",
        Rect::new(16.0, 14.0, 230.0, 28.0),
        18.0,
        Color::WHITE,
    );
    title.weight = FontWeight::BOLD;
    title.letter_spacing = 0.6;
    scene
        .layers
        .push(Layer::new("title", LayerKind::Text(title)));

    let mut multi = TextLayer::multiline(
        "Multi-line wrapping test that clamps cleanly after two visible lines with an ellipsis at the end when extra words overflow the box.",
        Rect::new(16.0, 48.0, 328.0, 46.0),
        13.0,
        Color::rgba(220, 224, 236, 235),
        2,
    );
    multi.overflow = TextOverflow::Ellipsis;
    scene
        .layers
        .push(Layer::new("multi", LayerKind::Text(multi)));

    let mut cjk = TextLayer::new(
        "東京ナイト · 音楽 日本語 中文 한국어",
        Rect::new(16.0, 104.0, 328.0, 28.0),
        16.0,
        Color::from_hex("#f8fafc").unwrap(),
    );
    cjk.align = TextAlign::Center;
    scene.layers.push(Layer::new("cjk", LayerKind::Text(cjk)));

    let emoji = TextLayer::new(
        "🎵 🎧 🔥 ❤️ ⭐ ✨",
        Rect::new(16.0, 142.0, 328.0, 36.0),
        22.0,
        Color::WHITE,
    );
    scene
        .layers
        .push(Layer::new("emoji", LayerKind::Text(emoji)));

    let png = renderer
        .render_to_png(
            &scene,
            &palette,
            Duration::ZERO,
            &InteractionState::default(),
        )
        .unwrap();

    let pm = renderer.pixmap().unwrap();
    let mut colorful_emoji_pixels = 0usize;
    for y in (142 * 2)..(178 * 2) {
        for x in (16 * 2)..(344 * 2) {
            let i = ((y * pm.width() + x) * 4) as usize;
            let (r, g, b) = (pm.data()[i], pm.data()[i + 1], pm.data()[i + 2]);
            let spread = r.max(g).max(b).saturating_sub(r.min(g).min(b));
            if spread > 40 {
                colorful_emoji_pixels += 1;
            }
        }
    }
    assert!(
        colorful_emoji_pixels > 200,
        "expected colorful emoji pixels, found {colorful_emoji_pixels}"
    );
    common::assert_golden("text_cjk_emoji", &png, 3, 0.005);
}
