use crate::common;

use std::time::Duration;

use scd_paint::{
    AccessibilityInfo, AccessibilityRole, AnimProperty, Animation, Border, ClipShape, Color,
    ColorRef, ColorRole, CornerRadii, CubicBezier, Easing, Glow, InteractionState, Keyframe,
    KeyframeValue, Layer, LayerId, LayerKind, LayerStyle, Paint, Palette, Point, Rect, Repeat,
    Scene, StateOverride, Transform2D,
};

#[test]
fn color_parsing_and_roles() {
    assert_eq!(Color::from_hex("#ff5500").unwrap(), Color::rgb(255, 85, 0));
    assert_eq!(
        Color::from_hex("#11223380").unwrap(),
        Color::rgba(0x11, 0x22, 0x33, 0x80)
    );
    assert_eq!(Color::from_hex("#f0a").unwrap(), Color::rgb(255, 0, 170));
    assert!(Color::from_hex("#12345").is_err());

    let palette = Palette::default().with_named("pink", Color::rgb(240, 120, 175));
    assert_eq!(
        ColorRef::role(ColorRole::Named("pink".into())).resolve(&palette),
        Color::rgb(240, 120, 175)
    );
    assert_eq!(
        ColorRef::role_alpha(ColorRole::Accent, 0.5)
            .resolve(&palette)
            .a,
        128
    );
}

#[test]
fn animation_keyframes_and_deadlines() {
    let mut scene = Scene::new(100.0, 100.0, 1.0);
    assert_eq!(scene.next_deadline(Duration::ZERO), None);

    let anim = Animation {
        property: AnimProperty::Opacity,
        duration: Duration::from_millis(500),
        delay: Duration::from_millis(100),
        repeat: Repeat::Once,
        alternate: false,
        paused: false,
        keyframes: vec![
            Keyframe::float(0.0, 0.2, Easing::CubicBezier(CubicBezier::EASE_IN_OUT)),
            Keyframe::float(1.0, 1.0, Easing::Linear),
        ],
    };
    let mut layer = Layer::new(
        "box",
        LayerKind::Rect {
            rect: Rect::new(0.0, 0.0, 50.0, 50.0),
            fill: Paint::solid(Color::WHITE),
            border: None,
        },
    );
    layer.animations.push(anim);
    scene.layers.push(layer);

    assert_eq!(
        scene.next_deadline(Duration::ZERO),
        Some(Duration::from_millis(100))
    );
    assert!(scene.next_deadline(Duration::from_millis(250)).is_some());
    assert_eq!(scene.next_deadline(Duration::from_millis(700)), None);

    let sample_mid = scene.layers[0].animations[0]
        .sample(Duration::from_millis(350))
        .unwrap();
    match sample_mid {
        KeyframeValue::Float(v) => assert!((v - 0.6).abs() < 0.08, "mid opacity {v}"),
        _ => panic!("expected float"),
    }

    scene.layers[0].animations[0].paused = true;
    assert_eq!(scene.next_deadline(Duration::from_millis(250)), None);
}

#[test]
fn redraw_only_on_change_and_damage() {
    let mut renderer = common::bundled_renderer();
    let palette = Palette::default();
    let state = InteractionState::default();
    let mut scene = Scene::new(200.0, 120.0, 2.0);
    scene.background = Some(ColorRef::hex("#111116").unwrap());
    scene.layers.push(Layer::new(
        "card",
        LayerKind::RoundedRect {
            rect: Rect::new(10.0, 10.0, 180.0, 100.0),
            radii: CornerRadii::uniform(12.0),
            fill: Paint::solid(Color::rgb(30, 30, 38)),
            border: None,
        },
    ));
    scene.layers.push(Layer::new(
        "dot",
        LayerKind::Ellipse {
            rect: Rect::new(20.0, 20.0, 16.0, 16.0),
            fill: Paint::solid(Color::rgb(34, 197, 94)),
            border: None,
        },
    ));

    let first = renderer
        .render(&scene, &palette, Duration::ZERO, &state)
        .unwrap();
    assert!(first.changed);
    assert_eq!(first.damage, Some(Rect::new(0.0, 0.0, 200.0, 120.0)));
    assert_eq!(renderer.render_count(), 1);

    let second = renderer
        .render(&scene, &palette, Duration::ZERO, &state)
        .unwrap();
    assert!(!second.changed);
    assert_eq!(second.damage, None);
    assert_eq!(renderer.render_count(), 1);

    if let LayerKind::Ellipse { fill, .. } = &mut scene.layers[1].kind {
        *fill = Paint::solid(Color::rgb(255, 85, 0));
    }
    let third = renderer
        .render(&scene, &palette, Duration::ZERO, &state)
        .unwrap();
    assert!(third.changed);
    assert_eq!(renderer.render_count(), 2);
    let dmg = third.damage.unwrap();
    assert!(
        dmg.width < 40.0 && dmg.height < 40.0,
        "expected local damage, got {dmg:?}"
    );
    let inc = renderer.premul_rgba().unwrap().to_vec();
    renderer.invalidate();
    renderer
        .render(&scene, &palette, Duration::ZERO, &state)
        .unwrap();
    let full = renderer.premul_rgba().unwrap();
    let worst = inc
        .as_chunks::<4>()
        .0
        .iter()
        .zip(full.as_chunks::<4>().0.iter())
        .map(|(a, b)| {
            a[0].abs_diff(b[0])
                .max(a[1].abs_diff(b[1]))
                .max(a[2].abs_diff(b[2]))
                .max(a[3].abs_diff(b[3]))
        })
        .max()
        .unwrap_or(0);
    assert!(worst <= 1, "incremental redraw worst channel diff {worst}");
}

#[test]
fn hit_testing_hover_pressed_and_a11y() {
    let mut renderer = common::bundled_renderer();
    let palette = Palette::default();
    let mut scene = Scene::new(240.0, 100.0, 2.0);

    let mut btn = Layer::new(
        "play-btn",
        LayerKind::RoundedRect {
            rect: Rect::new(20.0, 20.0, 60.0, 60.0),
            radii: CornerRadii::uniform(20.0),
            fill: Paint::solid(Color::rgb(255, 85, 0)),
            border: Some(Border::solid(1.0, Color::rgba(255, 255, 255, 60))),
        },
    )
    .with_interactive(AccessibilityInfo::new(AccessibilityRole::Button, "Play"));
    btn.hover_style = Some(StateOverride {
        fill: Some(Paint::solid(Color::rgb(255, 110, 30))),
        glow: Some(Glow::new(10.0, 1.0, Color::rgba(255, 85, 0, 180))),
        ..StateOverride::default()
    });
    btn.pressed_style = Some(StateOverride {
        scale: Some(0.94),
        ..StateOverride::default()
    });

    let clipped = Layer::new(
        "clipped-group",
        LayerKind::Group {
            bounds: Some(Rect::new(120.0, 20.0, 80.0, 60.0)),
            children: vec![
                Layer::new(
                    "next-btn",
                    LayerKind::Rect {
                        rect: Rect::new(110.0, 20.0, 100.0, 60.0),
                        fill: Paint::solid(Color::rgb(50, 50, 60)),
                        border: None,
                    },
                )
                .with_interactive(AccessibilityInfo::new(AccessibilityRole::Button, "Next"))
                .with_style(LayerStyle {
                    transform: Transform2D {
                        translate_x: 10.0,
                        ..Transform2D::IDENTITY
                    },
                    ..LayerStyle::default()
                }),
            ],
        },
    )
    .with_style(LayerStyle {
        clip: Some(ClipShape::Rect(Rect::new(120.0, 20.0, 80.0, 60.0))),
        ..LayerStyle::default()
    });

    scene.layers.push(btn);
    scene.layers.push(clipped);

    let idle = InteractionState::default();
    assert_eq!(
        scene.hit_test(Point::new(50.0, 50.0), Duration::ZERO, &idle),
        Some(LayerId::from("play-btn"))
    );
    assert_eq!(
        scene.hit_test(Point::new(21.0, 21.0), Duration::ZERO, &idle),
        None
    );
    assert_eq!(
        scene.hit_test(Point::new(115.0, 50.0), Duration::ZERO, &idle),
        None
    );
    assert_eq!(
        scene.hit_test(Point::new(140.0, 50.0), Duration::ZERO, &idle),
        Some(LayerId::from("next-btn"))
    );

    let hovered = InteractionState {
        hovered: Some(LayerId::from("play-btn")),
        pressed: None,
    };
    let a11y = scene.accessibility_list(Duration::ZERO, &hovered);
    assert_eq!(a11y.len(), 2);
    assert_eq!(a11y[0].name, "Play");
    assert!(a11y[0].hovered);
    assert!(!a11y[0].pressed);

    let p1 = renderer
        .render_to_png(&scene, &palette, Duration::ZERO, &idle)
        .unwrap();
    let p2 = renderer
        .render_to_png(&scene, &palette, Duration::ZERO, &hovered)
        .unwrap();
    assert_ne!(p1, p2);
}
