use scd_paint::{
    AccessibilityInfo, AccessibilityRole, Border, ClipShape, Color, ColorRef, ColorRole,
    CornerRadii, DashPattern, FontWeight, Glow, GradientStop, ImageFit, Layer, LayerKind,
    LayerStyle, LineCap, LineJoin, Paint, PathData, Point, RadialGradient, Rect, Shadow,
    StateOverride, StrokeStyle, TextLayer, TextOverflow,
};

pub fn build_clipped_body(card_rect: Rect, card_radii: CornerRadii) -> Layer {
    let mut title = TextLayer::new(
        "Nightcall · 東京ナイト 🎵🔥",
        Rect::new(112.0, 52.0, 192.0, 22.0),
        14.0,
        Color::WHITE,
    );
    title.weight = FontWeight::BOLD;

    let mut sub = TextLayer::multiline(
        "Kavinsky · Native CPU renderer with backdrop blur, CJK fallback and color emoji",
        Rect::new(112.0, 74.0, 192.0, 34.0),
        11.0,
        Color::rgba(255, 255, 255, 170),
        2,
    );
    sub.overflow = TextOverflow::Ellipsis;

    let mut play_btn = Layer::new(
        "btn-play",
        LayerKind::RoundedRect {
            rect: Rect::new(326.0, 52.0, 54.0, 54.0),
            radii: CornerRadii::uniform(15.0),
            fill: Paint::solid(ColorRef::role(ColorRole::Accent)),
            border: None,
        },
    )
    .with_interactive(AccessibilityInfo::new(AccessibilityRole::Button, "Play"))
    .with_style(LayerStyle {
        glows: vec![Glow::new(
            12.0,
            1.0,
            ColorRef::role_alpha(ColorRole::Accent, 0.6),
        )],
        ..LayerStyle::default()
    });
    play_btn.hover_style = Some(StateOverride {
        fill: Some(Paint::solid(Color::rgb(255, 110, 32))),
        ..StateOverride::default()
    });
    play_btn.pressed_style = Some(StateOverride {
        scale: Some(0.93),
        ..StateOverride::default()
    });

    let wave = PathData::new()
        .move_to(28.0, 146.0)
        .cubic_to(90.0, 120.0, 140.0, 172.0, 210.0, 142.0)
        .cubic_to(275.0, 116.0, 330.0, 168.0, 386.0, 144.0);

    let children = vec![
        Layer::new(
            "aura",
            LayerKind::Ellipse {
                rect: Rect::new(14.0, 32.0, 160.0, 100.0),
                fill: Paint::RadialGradient(RadialGradient {
                    center: Point::new(0.5, 0.5),
                    radius: 0.55,
                    focal: None,
                    stops: vec![
                        GradientStop::new(0.0, ColorRef::role_alpha(ColorRole::Cover, 0.48)),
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
        Layer::new(
            "cover",
            LayerKind::Image {
                rect: Rect::new(28.0, 48.0, 62.0, 62.0),
                key: "cover".into(),
                fit: ImageFit::Cover,
                radii: CornerRadii::uniform(10.0),
            },
        )
        .with_style(LayerStyle {
            shadows: vec![Shadow::new(0.0, 5.0, 10.0, 0.0, Color::rgba(0, 0, 0, 165))],
            ..LayerStyle::default()
        }),
        Layer::new(
            "glass",
            LayerKind::RoundedRect {
                rect: Rect::new(102.0, 46.0, 212.0, 66.0),
                radii: CornerRadii::uniform(12.0),
                fill: Paint::solid(Color::rgba(255, 255, 255, 18)),
                border: Some(Border::solid(1.0, Color::rgba(255, 255, 255, 28))),
            },
        )
        .with_style(LayerStyle {
            backdrop_blur: 6.0,
            ..LayerStyle::default()
        }),
        Layer::new("title", LayerKind::Text(title)),
        Layer::new("subtitle", LayerKind::Text(sub)),
        play_btn,
        Layer::new(
            "play-icon",
            LayerKind::Svg {
                rect: Rect::new(340.0, 66.0, 26.0, 26.0),
                key: "play".into(),
                tint: Some(ColorRef::Solid(Color::WHITE)),
                fit: ImageFit::Contain,
            },
        ),
        Layer::new(
            "wave",
            LayerKind::Path {
                path: wave,
                fill: Paint::None,
                stroke: Some(StrokeStyle {
                    width: 3.5,
                    paint: Paint::solid(ColorRef::role(ColorRole::Accent)),
                    cap: LineCap::Round,
                    join: LineJoin::Round,
                    dash: Some(DashPattern::new(vec![10.0, 5.0], 0.0)),
                }),
            },
        ),
    ];

    Layer::new(
        "clipped-body",
        LayerKind::Group {
            bounds: Some(card_rect),
            children,
        },
    )
    .with_style(LayerStyle {
        clip: Some(ClipShape::RoundedRect {
            rect: card_rect,
            radii: card_radii,
        }),
        ..LayerStyle::default()
    })
}
