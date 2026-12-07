use std::time::Duration;

use scd_paint::{
    AccessibilityInfo, AccessibilityRole, AnimProperty, Animation, Border, Color, ColorRef,
    ColorRole, CornerRadii, CubicBezier, DashPattern, Easing, FontWeight, Glow, GradientStop,
    ImageFit, Keyframe, Layer, LayerKind, LayerStyle, LinearGradient, Paint, Point, Rect, Repeat,
    Scene, Shadow, StateOverride, TextAlign, TextLayer, Transform2D,
};
use scd_surface::{WindowMaterial, WindowMode};

use crate::assets::{HEIGHT, WIDTH};
use crate::body::build_clipped_body;

pub struct DemoState {
    pub mode: WindowMode,
    pub click_through: bool,
    pub animating: bool,
    pub max_fps: Option<f32>,
    pub material: WindowMaterial,
    pub clicks: u64,
    pub last_action: String,
}

pub fn build_demo_scene(scale: f32, state: &DemoState) -> Scene {
    let mut scene = Scene::new(WIDTH, HEIGHT, scale);
    if let Some(fps) = state.max_fps {
        scene = scene.with_max_fps(fps);
    }
    let card_rect = Rect::new(14.0, 14.0, WIDTH - 28.0, HEIGHT - 28.0);
    let card_radii = CornerRadii::per_corner(22.0, 14.0, 22.0, 14.0);
    let bg_alpha = if state.material == WindowMaterial::None {
        242
    } else {
        196
    };

    let border = if state.click_through {
        Border::dashed(
            1.6,
            ColorRef::role(ColorRole::Named("warn".into())),
            DashPattern::new(vec![7.0, 4.0], 0.0),
        )
    } else if state.mode == WindowMode::OverlayNoFocus {
        Border::solid(1.2, ColorRef::role_alpha(ColorRole::Accent, 0.55))
    } else {
        Border::solid(1.0, Color::rgba(255, 255, 255, 34))
    };

    scene.layers.push(
        Layer::new(
            "chassis",
            LayerKind::RoundedRect {
                rect: card_rect,
                radii: card_radii,
                fill: Paint::LinearGradient(LinearGradient {
                    start: Point::new(0.0, 0.0),
                    end: Point::new(0.0, 1.0),
                    stops: vec![
                        GradientStop::new(0.0, Color::rgba(28, 28, 36, bg_alpha)),
                        GradientStop::new(1.0, Color::rgba(15, 15, 21, bg_alpha)),
                    ],
                }),
                border: Some(border),
            },
        )
        .with_style(LayerStyle {
            shadows: vec![Shadow::new(0.0, 8.0, 14.0, 0.0, Color::rgba(0, 0, 0, 170))],
            ..LayerStyle::default()
        }),
    );

    scene.layers.push(build_pulse_dot(state.animating));
    add_header_text(&mut scene, state);
    scene.layers.push(build_clipped_body(card_rect, card_radii));

    let buttons = [
        (
            "btn-normal",
            "[1] Normal",
            26.0,
            82.0,
            state.mode == WindowMode::Normal,
        ),
        (
            "btn-overlay",
            "[2] On-Top",
            114.0,
            86.0,
            state.mode == WindowMode::OverlayNoFocus,
        ),
        ("btn-ct", "[3] Thru", 206.0, 64.0, state.click_through),
        ("btn-anim", "[A] Anim", 276.0, 58.0, state.animating),
        ("btn-dump", "[P] PNG", 340.0, 54.0, false),
    ];
    for (id, label, x, w, active) in buttons {
        scene
            .layers
            .push(make_button(id, label, Rect::new(x, 184.0, w, 34.0), active));
    }

    scene.layers.push(
        Layer::new(
            "sticker",
            LayerKind::Svg {
                rect: Rect::new(WIDTH - 36.0, 2.0, 32.0, 32.0),
                key: "star".into(),
                tint: None,
                fit: ImageFit::Contain,
            },
        )
        .with_style(LayerStyle {
            transform: Transform2D {
                rotate_deg: 14.0,
                ..Transform2D::IDENTITY
            },
            shadows: vec![Shadow::new(
                0.0,
                4.0,
                8.0,
                0.0,
                Color::rgba(236, 72, 153, 150),
            )],
            ..LayerStyle::default()
        }),
    );
    scene.layers.push(Layer::new(
        "game-icon",
        LayerKind::Svg {
            rect: Rect::new(WIDTH - 62.0, 22.0, 18.0, 18.0),
            key: "game".into(),
            tint: Some(ColorRef::role(ColorRole::Accent)),
            fit: ImageFit::Contain,
        },
    ));
    scene
}

fn build_pulse_dot(animating: bool) -> Layer {
    let mut dot = Layer::new(
        "live-dot",
        LayerKind::Ellipse {
            rect: Rect::new(28.0, 27.0, 8.0, 8.0),
            fill: Paint::solid(ColorRef::role(ColorRole::Named("ok".into()))),
            border: None,
        },
    )
    .with_style(LayerStyle {
        glows: vec![Glow::new(
            8.0,
            1.0,
            ColorRef::role_alpha(ColorRole::Named("ok".into()), 0.75),
        )],
        ..LayerStyle::default()
    });
    for prop in [AnimProperty::ScaleX, AnimProperty::ScaleY] {
        dot.animations.push(Animation {
            property: prop,
            duration: Duration::from_millis(900),
            delay: Duration::ZERO,
            repeat: Repeat::Infinite,
            alternate: true,
            paused: !animating,
            keyframes: vec![
                Keyframe::float(0.0, 0.85, Easing::CubicBezier(CubicBezier::EASE_IN_OUT)),
                Keyframe::float(1.0, 1.35, Easing::Linear),
            ],
        });
    }
    dot
}

fn add_header_text(scene: &mut Scene, state: &DemoState) {
    let badge_text = if state.click_through {
        "CLICK-THROUGH"
    } else if state.mode == WindowMode::OverlayNoFocus {
        "OVERLAY NO-FOCUS"
    } else {
        "NORMAL MODE"
    };
    let mut badge = TextLayer::new(
        badge_text,
        Rect::new(44.0, 24.0, 170.0, 16.0),
        10.0,
        if state.click_through {
            ColorRef::role(ColorRole::Named("warn".into()))
        } else {
            ColorRef::role(ColorRole::Accent)
        },
    );
    badge.weight = FontWeight::BOLD;
    badge.letter_spacing = 1.0;
    scene
        .layers
        .push(Layer::new("mode-badge", LayerKind::Text(badge)));
    scene.layers.push(Layer::new(
        "status",
        LayerKind::Text(TextLayer::new(
            format!("clicks: {} · {}", state.clicks, state.last_action),
            Rect::new(210.0, 24.0, 140.0, 16.0),
            10.0,
            Color::rgba(255, 255, 255, 140),
        )),
    ));
}

fn make_button(id: &str, label: &str, rect: Rect, active: bool) -> Layer {
    let bg = if active {
        ColorRef::role_alpha(ColorRole::Accent, 0.28)
    } else {
        ColorRef::Solid(Color::rgba(255, 255, 255, 16))
    };
    let border_c = if active {
        ColorRef::role(ColorRole::Accent)
    } else {
        ColorRef::Solid(Color::rgba(255, 255, 255, 36))
    };
    let mut btn = Layer::new(
        id,
        LayerKind::RoundedRect {
            rect,
            radii: CornerRadii::uniform(9.0),
            fill: Paint::solid(bg),
            border: Some(Border::solid(1.0, border_c)),
        },
    )
    .with_interactive(AccessibilityInfo::new(AccessibilityRole::Button, label));
    btn.hover_style = Some(StateOverride {
        fill: Some(Paint::solid(Color::rgba(255, 255, 255, 34))),
        ..StateOverride::default()
    });
    btn.pressed_style = Some(StateOverride {
        scale: Some(0.95),
        ..StateOverride::default()
    });
    let mut txt = TextLayer::new(
        label,
        Rect::new(rect.x + 4.0, rect.y + 9.0, rect.width - 8.0, 18.0),
        11.0,
        Color::WHITE,
    );
    txt.align = TextAlign::Center;
    txt.weight = FontWeight::MEDIUM;
    Layer::new(
        format!("{id}-wrap"),
        LayerKind::Group {
            bounds: Some(rect),
            children: vec![btn, Layer::new(format!("{id}-txt"), LayerKind::Text(txt))],
        },
    )
}
