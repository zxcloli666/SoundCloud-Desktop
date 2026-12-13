use std::time::Duration;

use scd_paint::{
    AnimProperty, Animation, CacheLimits, Color, CornerRadii, Easing, InteractionState, Keyframe,
    Layer, LayerKind, LayerStyle, Paint, Palette, Rect, Renderer, Repeat, Scene, Shadow,
};

#[test]
fn caches_hit_on_warm_redraw_and_respect_byte_limits() {
    let limits = CacheLimits {
        shadow_bytes: 512 * 1024,
        layer_blur_bytes: 512 * 1024,
        backdrop_blur_bytes: 512 * 1024,
        subtree_bytes: 512 * 1024,
        ..CacheLimits::default()
    };
    let mut renderer = Renderer::with_cache_limits(limits, false);
    let palette = Palette::default();
    let state = InteractionState::default();

    let mut scene = Scene::new(160.0, 100.0, 2.0);
    scene.layers.push(
        Layer::new(
            "bg",
            LayerKind::RoundedRect {
                rect: Rect::new(10.0, 10.0, 140.0, 80.0),
                radii: CornerRadii::uniform(12.0),
                fill: Paint::solid(Color::rgba(30, 30, 42, 240)),
                border: None,
            },
        )
        .with_style(LayerStyle {
            shadows: vec![Shadow::new(0.0, 4.0, 10.0, 0.0, Color::rgba(0, 0, 0, 160))],
            ..LayerStyle::default()
        }),
    );
    scene.layers.push(
        Layer::new(
            "orb",
            LayerKind::Ellipse {
                rect: Rect::new(20.0, 20.0, 40.0, 40.0),
                fill: Paint::solid(Color::rgba(255, 85, 0, 180)),
                border: None,
            },
        )
        .with_style(LayerStyle {
            blur: 6.0,
            ..LayerStyle::default()
        }),
    );
    scene.layers.push(
        Layer::new(
            "glass",
            LayerKind::RoundedRect {
                rect: Rect::new(40.0, 25.0, 80.0, 40.0),
                radii: CornerRadii::uniform(8.0),
                fill: Paint::solid(Color::rgba(255, 255, 255, 20)),
                border: None,
            },
        )
        .with_style(LayerStyle {
            backdrop_blur: 4.0,
            ..LayerStyle::default()
        }),
    );

    renderer
        .render(&scene, &palette, Duration::ZERO, &state)
        .unwrap();
    let s1 = renderer.cache_stats();
    assert_eq!(s1.shadows.misses, 1);
    assert_eq!(s1.layer_blurs.misses, 1);
    assert_eq!(s1.backdrop_blurs.misses, 1);

    renderer.invalidate();
    renderer
        .render(&scene, &palette, Duration::ZERO, &state)
        .unwrap();
    let s2 = renderer.cache_stats();
    assert_eq!(s2.shadows.hits, 1);
    assert_eq!(s2.layer_blurs.hits, 1);
    assert_eq!(s2.backdrop_blurs.hits, 1);
    assert!(s2.shadows.used_bytes <= limits.shadow_bytes);
    assert!(s2.layer_blurs.used_bytes <= limits.layer_blur_bytes);
    assert!(s2.backdrop_blurs.used_bytes <= limits.backdrop_blur_bytes);

    let mut scene_above = scene.clone();
    scene_above.layers.push(Layer::new(
        "top-dot",
        LayerKind::Ellipse {
            rect: Rect::new(130.0, 12.0, 8.0, 8.0),
            fill: Paint::solid(Color::rgb(0, 255, 100)),
            border: None,
        },
    ));
    renderer.invalidate();
    renderer
        .render(&scene_above, &palette, Duration::ZERO, &state)
        .unwrap();
    let s3 = renderer.cache_stats();
    assert_eq!(s3.backdrop_blurs.hits, 2);
    assert_eq!(s3.backdrop_blurs.misses, 1);

    let mut scene_under = scene;
    scene_under.layers[1].style.transform.translate_x = 12.0;
    renderer.invalidate();
    renderer
        .render(&scene_under, &palette, Duration::ZERO, &state)
        .unwrap();
    let s4 = renderer.cache_stats();
    assert_eq!(s4.backdrop_blurs.misses, 2);
}

#[test]
fn scene_max_fps_caps_deadline_and_stays_none_when_idle() {
    let mut scene = Scene::new(100.0, 60.0, 1.0).with_max_fps(30.0);
    assert_eq!(scene.next_deadline(Duration::ZERO), None);

    let mut dot = Layer::new(
        "dot",
        LayerKind::Ellipse {
            rect: Rect::new(10.0, 10.0, 10.0, 10.0),
            fill: Paint::solid(Color::WHITE),
            border: None,
        },
    );
    dot.animations.push(Animation {
        property: AnimProperty::Opacity,
        duration: Duration::from_secs(1),
        delay: Duration::ZERO,
        repeat: Repeat::Infinite,
        alternate: true,
        paused: false,
        keyframes: vec![
            Keyframe::float(0.0, 0.2, Easing::Linear),
            Keyframe::float(1.0, 1.0, Easing::Linear),
        ],
    });
    scene.layers.push(dot);

    let d = scene.next_deadline(Duration::from_millis(100)).unwrap();
    let delta_ms = (d - Duration::from_millis(100)).as_secs_f64() * 1000.0;
    assert!(
        (delta_ms - 33.333).abs() < 0.5,
        "expected ~33.33ms, got {delta_ms}"
    );
}
