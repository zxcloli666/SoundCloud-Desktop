use std::io::Cursor;
use std::path::Path;
use std::time::{Duration, Instant};

use image::{ImageFormat, Rgba, RgbaImage};
use scd_paint::{
    AnimProperty, Animation, Border, Color, ColorRef, ColorRole, CornerRadii, CubicBezier, Easing,
    FontWeight, Glow, GradientStop, ImageFit, InteractionState, Keyframe, Layer, LayerKind,
    LayerStyle, LinearGradient, Paint, Palette, Point, RadialGradient, Rect, Renderer, Repeat,
    Scene, Shadow, TextLayer,
};

const PLAY_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill="#fff" d="M8 5v14l11-7z"/></svg>"##;

fn main() {
    let mut renderer = Renderer::without_system_fonts();
    let fonts = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/fonts");
    renderer
        .fonts()
        .load_font_file(fonts.join("test-sans-regular.ttf"))
        .unwrap();
    renderer
        .fonts()
        .load_font_file(fonts.join("test-sans-bold.ttf"))
        .unwrap();
    renderer
        .fonts()
        .load_font_file(fonts.join("test-cjk.ttf"))
        .unwrap();
    renderer
        .fonts()
        .load_font_file(fonts.join("test-emoji.ttf"))
        .unwrap();
    renderer.fonts().set_sans_serif_family("Roboto");

    let mut img = RgbaImage::new(128, 128);
    for y in 0..128 {
        for x in 0..128 {
            img.put_pixel(x, y, Rgba([(x * 2) as u8, (y * 2) as u8, 180, 255]));
        }
    }
    let mut buf = Cursor::new(Vec::new());
    img.write_to(&mut buf, ImageFormat::Png).unwrap();
    renderer
        .cache()
        .insert_encoded("cover", buf.get_ref())
        .unwrap();
    renderer.cache().insert_svg("play", PLAY_SVG).unwrap();

    let scene = build_card_scene(false);
    let palette = Palette::default();
    let state = InteractionState::default();

    let t_cold = Instant::now();
    renderer
        .render(&scene, &palette, Duration::ZERO, &state)
        .unwrap();
    let cold_ms = t_cold.elapsed().as_secs_f64() * 1000.0;
    println!("360x120@2x cold first frame: {cold_ms:.3}ms");

    for _ in 0..10 {
        renderer.invalidate();
        renderer
            .render(&scene, &palette, Duration::ZERO, &state)
            .unwrap();
    }

    let mut out_path = None;
    let mut warm_iters = 200usize;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--out" => out_path = args.next(),
            "--iters" => {
                if let Some(v) = args.next() {
                    warm_iters = v.parse().unwrap_or(200);
                }
            }
            other => out_path = Some(other.to_string()),
        }
    }

    let mut samples_ms = Vec::with_capacity(warm_iters);
    for _ in 0..warm_iters {
        renderer.invalidate();
        let t0 = Instant::now();
        renderer
            .render(&scene, &palette, Duration::ZERO, &state)
            .unwrap();
        samples_ms.push(t0.elapsed().as_secs_f64() * 1000.0);
    }
    print_percentiles(
        &format!("360x120@2x warm full redraw ({warm_iters} runs)"),
        &mut samples_ms,
    );
    let st = renderer.cache_stats();
    println!(
        "CACHE_STATS total_bytes={} shadows={}/{} blurs={}/{} backdrop={}/{} text={}/{} img={}/{}",
        st.total_used_bytes(),
        st.shadows.hits,
        st.shadows.misses,
        st.layer_blurs.hits,
        st.layer_blurs.misses,
        st.backdrop_blurs.hits,
        st.backdrop_blurs.misses,
        st.text_bitmaps.hits,
        st.text_bitmaps.misses,
        st.image_scaled.hits,
        st.image_scaled.misses,
    );

    if let Some(out) = out_path {
        let png = renderer.encode_png().unwrap();
        std::fs::write(out, png).unwrap();
    }

    let anim_scene = build_card_scene(true);
    renderer.invalidate();
    renderer
        .render(&anim_scene, &palette, Duration::ZERO, &state)
        .unwrap();
    let mut cross_ms = Vec::with_capacity(120);
    for i in 1..=120u64 {
        let t0 = Instant::now();
        renderer
            .render(&anim_scene, &palette, Duration::from_millis(i * 16), &state)
            .unwrap();
        cross_ms.push(t0.elapsed().as_secs_f64() * 1000.0);
    }
    print_percentiles(
        "360x120@2x anim crossing backdrop blur (120 runs)",
        &mut cross_ms,
    );
}

fn print_percentiles(label: &str, samples: &mut [f64]) {
    samples.sort_by(|a, b| a.total_cmp(b));
    let p50 = samples[samples.len() / 2];
    let p95 = samples[(samples.len() * 95) / 100];
    let min = samples[0];
    let max = samples[samples.len() - 1];
    println!("{label}: min={min:.3}ms p50={p50:.3}ms p95={p95:.3}ms max={max:.3}ms");
}

fn build_card_scene(animate_under_blur: bool) -> Scene {
    let mut scene = Scene::new(360.0, 120.0, 2.0);
    scene.layers.push(
        Layer::new(
            "card",
            LayerKind::RoundedRect {
                rect: Rect::new(8.0, 8.0, 344.0, 104.0),
                radii: CornerRadii::uniform(18.0),
                fill: Paint::LinearGradient(LinearGradient {
                    start: Point::new(0.0, 0.0),
                    end: Point::new(0.0, 1.0),
                    stops: vec![
                        GradientStop::new(0.0, Color::rgba(28, 28, 36, 240)),
                        GradientStop::new(1.0, Color::rgba(16, 16, 22, 248)),
                    ],
                }),
                border: Some(Border::solid(1.0, Color::rgba(255, 255, 255, 28))),
            },
        )
        .with_style(LayerStyle {
            shadows: vec![Shadow::new(0.0, 6.0, 16.0, 0.0, Color::rgba(0, 0, 0, 160))],
            ..LayerStyle::default()
        }),
    );

    scene.layers.push(
        Layer::new(
            "cover-aura",
            LayerKind::Ellipse {
                rect: Rect::new(8.0, 8.0, 140.0, 96.0),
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

    if animate_under_blur {
        let mut sweep = Layer::new(
            "blur-sweep",
            LayerKind::Ellipse {
                rect: Rect::new(100.0, 30.0, 34.0, 34.0),
                fill: Paint::solid(ColorRef::role_alpha(ColorRole::Accent, 0.75)),
                border: None,
            },
        );
        sweep.animations.push(Animation {
            property: AnimProperty::TranslateX,
            duration: Duration::from_millis(1200),
            delay: Duration::ZERO,
            repeat: Repeat::Infinite,
            alternate: true,
            paused: false,
            keyframes: vec![
                Keyframe::float(0.0, 0.0, Easing::CubicBezier(CubicBezier::EASE_IN_OUT)),
                Keyframe::float(1.0, 120.0, Easing::Linear),
            ],
        });
        scene.layers.push(sweep);
    }

    scene.layers.push(
        Layer::new(
            "cover",
            LayerKind::Image {
                rect: Rect::new(22.0, 24.0, 68.0, 68.0),
                key: "cover".into(),
                fit: ImageFit::Cover,
                radii: CornerRadii::uniform(10.0),
            },
        )
        .with_style(LayerStyle {
            shadows: vec![Shadow::new(0.0, 4.0, 10.0, 0.0, Color::rgba(0, 0, 0, 150))],
            ..LayerStyle::default()
        }),
    );

    scene.layers.push(
        Layer::new(
            "glass-badge",
            LayerKind::RoundedRect {
                rect: Rect::new(104.0, 22.0, 150.0, 50.0),
                radii: CornerRadii::uniform(10.0),
                fill: Paint::solid(Color::rgba(255, 255, 255, 16)),
                border: Some(Border::solid(1.0, Color::rgba(255, 255, 255, 24))),
            },
        )
        .with_style(LayerStyle {
            backdrop_blur: 6.0,
            ..LayerStyle::default()
        }),
    );

    let mut title = TextLayer::new(
        "Nightcall · 東京 🎵",
        Rect::new(112.0, 28.0, 134.0, 22.0),
        14.0,
        Color::WHITE,
    );
    title.weight = FontWeight::BOLD;
    scene
        .layers
        .push(Layer::new("title", LayerKind::Text(title)));

    let artist = TextLayer::new(
        "Kavinsky",
        Rect::new(112.0, 49.0, 134.0, 18.0),
        11.5,
        Color::rgba(255, 255, 255, 165),
    );
    scene
        .layers
        .push(Layer::new("artist", LayerKind::Text(artist)));

    scene.layers.push(
        Layer::new(
            "play-bg",
            LayerKind::RoundedRect {
                rect: Rect::new(274.0, 32.0, 56.0, 56.0),
                radii: CornerRadii::uniform(16.0),
                fill: Paint::solid(ColorRef::role(ColorRole::Accent)),
                border: None,
            },
        )
        .with_style(LayerStyle {
            glows: vec![Glow::new(
                12.0,
                1.0,
                ColorRef::role_alpha(ColorRole::Accent, 0.6),
            )],
            ..LayerStyle::default()
        }),
    );
    scene.layers.push(Layer::new(
        "play-icon",
        LayerKind::Svg {
            rect: Rect::new(288.0, 46.0, 28.0, 28.0),
            key: "play".into(),
            tint: Some(ColorRef::Solid(Color::WHITE)),
            fit: ImageFit::Contain,
        },
    ));
    scene
}
