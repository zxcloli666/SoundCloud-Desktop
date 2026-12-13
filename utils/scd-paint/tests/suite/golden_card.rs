use crate::common;

use std::time::Duration;

use image::ImageFormat;
use scd_paint::{
    AccessibilityInfo, AccessibilityRole, Border, Color, ColorRef, ColorRole, CornerRadii,
    DashPattern, FontWeight, Glow, GradientStop, ImageFit, InteractionState, Layer, LayerKind,
    LayerStyle, LinearGradient, Paint, Palette, Point, RadialGradient, Rect, Scene, Shadow,
    TextLayer,
};

#[test]
fn golden_mini_player_card() {
    let mut renderer = common::bundled_renderer();
    let cover = common::make_cover_rgba(128);
    let png_bytes = common::encode_image_bytes(&cover, ImageFormat::Png);
    renderer
        .cache()
        .insert_encoded("cover", &png_bytes)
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
    let mut scene = Scene::new(360.0, 120.0, 2.0);

    scene.layers.push(
        Layer::new(
            "chassis",
            LayerKind::RoundedRect {
                rect: Rect::new(8.0, 8.0, 344.0, 104.0),
                radii: CornerRadii::uniform(18.0),
                fill: Paint::LinearGradient(LinearGradient {
                    start: Point::new(0.0, 0.0),
                    end: Point::new(0.0, 1.0),
                    stops: vec![
                        GradientStop::new(0.0, Color::rgba(28, 28, 34, 240)),
                        GradientStop::new(1.0, Color::rgba(16, 16, 22, 250)),
                    ],
                }),
                border: Some(Border::dashed(
                    1.0,
                    Color::rgba(255, 255, 255, 42),
                    DashPattern::new(vec![5.0, 3.0], 0.0),
                )),
            },
        )
        .with_style(LayerStyle {
            shadows: vec![Shadow::new(0.0, 6.0, 14.0, 0.0, Color::rgba(0, 0, 0, 170))],
            ..LayerStyle::default()
        }),
    );

    scene.layers.push(
        Layer::new(
            "aura",
            LayerKind::Ellipse {
                rect: Rect::new(8.0, 6.0, 150.0, 90.0),
                fill: Paint::RadialGradient(RadialGradient {
                    center: Point::new(0.5, 0.5),
                    radius: 0.55,
                    focal: None,
                    stops: vec![
                        GradientStop::new(0.0, ColorRef::role_alpha(ColorRole::Cover, 0.45)),
                        GradientStop::new(1.0, Color::TRANSPARENT),
                    ],
                }),
                border: None,
            },
        )
        .with_style(LayerStyle {
            blur: 10.0,
            ..LayerStyle::default()
        }),
    );

    scene.layers.push(
        Layer::new(
            "cover",
            LayerKind::Image {
                rect: Rect::new(22.0, 26.0, 66.0, 66.0),
                key: "cover".into(),
                fit: ImageFit::Cover,
                radii: CornerRadii::uniform(10.0),
            },
        )
        .with_style(LayerStyle {
            shadows: vec![Shadow::new(0.0, 4.0, 10.0, 0.0, Color::rgba(0, 0, 0, 160))],
            ..LayerStyle::default()
        }),
    );

    scene.layers.push(
        Layer::new(
            "glass",
            LayerKind::RoundedRect {
                rect: Rect::new(100.0, 22.0, 164.0, 50.0),
                radii: CornerRadii::uniform(10.0),
                fill: Paint::solid(Color::rgba(255, 255, 255, 18)),
                border: Some(Border::solid(1.0, Color::rgba(255, 255, 255, 28))),
            },
        )
        .with_style(LayerStyle {
            backdrop_blur: 6.0,
            ..LayerStyle::default()
        }),
    );

    let mut title = TextLayer::new(
        "Nightcall · 東京 🎵",
        Rect::new(108.0, 28.0, 148.0, 22.0),
        14.0,
        Color::WHITE,
    );
    title.weight = FontWeight::BOLD;
    scene
        .layers
        .push(Layer::new("title", LayerKind::Text(title)));

    scene.layers.push(Layer::new(
        "artist",
        LayerKind::Text(TextLayer::new(
            "Kavinsky",
            Rect::new(108.0, 49.0, 148.0, 18.0),
            11.5,
            Color::rgba(255, 255, 255, 165),
        )),
    ));

    let bars = [
        8.0, 14.0, 10.0, 18.0, 13.0, 16.0, 9.0, 12.0, 7.0, 11.0, 15.0, 8.0,
    ];
    for (i, h) in bars.iter().enumerate() {
        let color = if i < 6 {
            ColorRef::role(ColorRole::Accent)
        } else {
            ColorRef::Solid(Color::rgba(255, 255, 255, 58))
        };
        scene.layers.push(Layer::new(
            format!("bar-{i}"),
            LayerKind::RoundedRect {
                rect: Rect::new(102.0 + i as f32 * 13.0, 96.0 - *h, 8.0, *h),
                radii: CornerRadii::uniform(3.0),
                fill: Paint::solid(color),
                border: None,
            },
        ));
    }

    scene.layers.push(
        Layer::new(
            "play",
            LayerKind::RoundedRect {
                rect: Rect::new(280.0, 32.0, 56.0, 56.0),
                radii: CornerRadii::uniform(16.0),
                fill: Paint::solid(ColorRef::role(ColorRole::Accent)),
                border: None,
            },
        )
        .with_interactive(AccessibilityInfo::new(AccessibilityRole::Button, "Play"))
        .with_style(LayerStyle {
            glows: vec![Glow::new(
                12.0,
                1.0,
                ColorRef::role_alpha(ColorRole::Accent, 0.65),
            )],
            ..LayerStyle::default()
        }),
    );
    scene.layers.push(Layer::new(
        "play-icon",
        LayerKind::Svg {
            rect: Rect::new(294.0, 46.0, 28.0, 28.0),
            key: "play".into(),
            tint: Some(ColorRef::Solid(Color::WHITE)),
            fit: ImageFit::Contain,
        },
    ));
    scene.layers.push(Layer::new(
        "sticker",
        LayerKind::Svg {
            rect: Rect::new(324.0, 2.0, 28.0, 28.0),
            key: "star".into(),
            tint: None,
            fit: ImageFit::Contain,
        },
    ));

    let png = renderer
        .render_to_png(
            &scene,
            &palette,
            Duration::ZERO,
            &InteractionState::default(),
        )
        .unwrap();
    common::assert_golden("mini_player_card", &png, 3, 0.005);
}
