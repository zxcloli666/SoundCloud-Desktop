use crate::common;

use std::time::Duration;

use scd_paint::{
    Border, ClipShape, Color, ColorRef, ColorRole, CornerRadii, DashPattern, Glow, GradientStop,
    InteractionState, Layer, LayerKind, LayerStyle, LineCap, LineJoin, LinearGradient, Paint,
    Palette, PathData, Point, RadialGradient, Rect, Scene, Shadow, StrokeStyle, Transform2D,
};

#[test]
fn golden_shapes_and_gradients() {
    let mut renderer = common::bundled_renderer();
    let palette = Palette::default().with_named("badge", Color::from_hex("#22c55e").unwrap());
    let mut scene = Scene::new(320.0, 200.0, 2.0);
    scene.background = Some(ColorRef::hex("#121218").unwrap());

    scene.layers.push(Layer::new(
        "rect",
        LayerKind::Rect {
            rect: Rect::new(14.0, 14.0, 80.0, 56.0),
            fill: Paint::solid(ColorRef::role(ColorRole::Accent)),
            border: Some(Border::solid(2.0, ColorRef::hex("#ffffff44").unwrap())),
        },
    ));

    scene.layers.push(Layer::new(
        "rrect",
        LayerKind::RoundedRect {
            rect: Rect::new(112.0, 14.0, 96.0, 56.0),
            radii: CornerRadii::per_corner(4.0, 22.0, 6.0, 22.0),
            fill: Paint::LinearGradient(LinearGradient {
                start: Point::new(0.0, 0.0),
                end: Point::new(1.0, 1.0),
                stops: vec![
                    GradientStop::new(0.0, Color::from_hex("#ff5500").unwrap()),
                    GradientStop::new(0.5, Color::from_hex("#ec4899").unwrap()),
                    GradientStop::new(1.0, Color::from_hex("#3b82f6").unwrap()),
                ],
            }),
            border: Some(Border::dashed(
                2.0,
                Color::from_hex("#ffe4e6").unwrap(),
                DashPattern::new(vec![6.0, 4.0], 0.0),
            )),
        },
    ));

    scene.layers.push(Layer::new(
        "ellipse",
        LayerKind::Ellipse {
            rect: Rect::new(228.0, 14.0, 74.0, 56.0),
            fill: Paint::RadialGradient(RadialGradient {
                center: Point::new(0.5, 0.5),
                radius: 0.55,
                focal: Some(Point::new(0.35, 0.35)),
                stops: vec![
                    GradientStop::new(0.0, Color::from_hex("#fff59d").unwrap()),
                    GradientStop::new(0.6, ColorRef::role(ColorRole::Named("badge".into()))),
                    GradientStop::new(1.0, Color::from_hex("#064e3b").unwrap()),
                ],
            }),
            border: None,
        },
    ));

    let wave = PathData::new()
        .move_to(20.0, 140.0)
        .cubic_to(80.0, 80.0, 140.0, 190.0, 200.0, 130.0)
        .quad_to(255.0, 85.0, 300.0, 145.0);
    scene.layers.push(Layer::new(
        "wave",
        LayerKind::Path {
            path: wave,
            fill: Paint::None,
            stroke: Some(StrokeStyle {
                width: 4.5,
                paint: Paint::solid(ColorRef::role_alpha(ColorRole::Cover, 0.9)),
                cap: LineCap::Round,
                join: LineJoin::Round,
                dash: Some(DashPattern::new(vec![14.0, 7.0], 0.0)),
            }),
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
    common::assert_golden("shapes_gradients", &png, 3, 0.005);
}

#[test]
fn golden_effects_and_clip() {
    let mut renderer = common::bundled_renderer();
    let palette = Palette::default();
    let mut scene = Scene::new(320.0, 200.0, 2.0);
    scene.background = Some(ColorRef::hex("#101117").unwrap());

    scene.layers.push(Layer::new(
        "bg-stripe-1",
        LayerKind::Rect {
            rect: Rect::new(20.0, 20.0, 280.0, 36.0),
            fill: Paint::solid(Color::from_hex("#ff5500").unwrap()),
            border: None,
        },
    ));
    scene.layers.push(Layer::new(
        "bg-stripe-2",
        LayerKind::Rect {
            rect: Rect::new(20.0, 68.0, 280.0, 36.0),
            fill: Paint::solid(Color::from_hex("#38bdf8").unwrap()),
            border: None,
        },
    ));

    let mut glass_style = LayerStyle {
        backdrop_blur: 8.0,
        shadows: vec![Shadow::new(0.0, 8.0, 16.0, 0.0, Color::rgba(0, 0, 0, 180))],
        ..LayerStyle::default()
    };
    scene.layers.push(
        Layer::new(
            "glass",
            LayerKind::RoundedRect {
                rect: Rect::new(40.0, 28.0, 130.0, 84.0),
                radii: CornerRadii::uniform(16.0),
                fill: Paint::solid(Color::rgba(22, 22, 28, 128)),
                border: Some(Border::solid(1.0, Color::rgba(255, 255, 255, 64))),
            },
        )
        .with_style(glass_style.clone()),
    );

    glass_style.backdrop_blur = 0.0;
    glass_style.shadows.clear();
    glass_style
        .glows
        .push(Glow::new(14.0, 2.0, Color::rgba(255, 85, 0, 210)));
    glass_style.transform = Transform2D {
        rotate_deg: -12.0,
        scale_x: 1.08,
        scale_y: 1.08,
        ..Transform2D::IDENTITY
    };
    scene.layers.push(
        Layer::new(
            "glow-pill",
            LayerKind::RoundedRect {
                rect: Rect::new(205.0, 40.0, 76.0, 44.0),
                radii: CornerRadii::uniform(12.0),
                fill: Paint::solid(Color::from_hex("#ff5500").unwrap()),
                border: None,
            },
        )
        .with_style(glass_style),
    );

    let tri = PathData::new()
        .move_to(160.0, 124.0)
        .line_to(240.0, 186.0)
        .line_to(80.0, 186.0)
        .close();
    let clip_group = Layer::new(
        "clip-group",
        LayerKind::Group {
            bounds: Some(Rect::new(80.0, 124.0, 160.0, 62.0)),
            children: vec![
                Layer::new(
                    "clipped-rect",
                    LayerKind::Rect {
                        rect: Rect::new(70.0, 120.0, 180.0, 70.0),
                        fill: Paint::solid(Color::from_hex("#a855f7").unwrap()),
                        border: None,
                    },
                ),
                Layer::new(
                    "clipped-blur",
                    LayerKind::Ellipse {
                        rect: Rect::new(125.0, 134.0, 70.0, 46.0),
                        fill: Paint::solid(Color::from_hex("#facc15").unwrap()),
                        border: None,
                    },
                )
                .with_style(LayerStyle {
                    blur: 4.0,
                    opacity: 0.85,
                    ..LayerStyle::default()
                }),
            ],
        },
    )
    .with_style(LayerStyle {
        clip: Some(ClipShape::Path(tri)),
        ..LayerStyle::default()
    });
    scene.layers.push(clip_group);

    let png = renderer
        .render_to_png(
            &scene,
            &palette,
            Duration::ZERO,
            &InteractionState::default(),
        )
        .unwrap();
    common::assert_golden("effects_clip", &png, 3, 0.005);
}
