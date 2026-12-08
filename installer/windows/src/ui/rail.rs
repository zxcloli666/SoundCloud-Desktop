use scd_native_ui::dialog::theme::{
    DANGER, DIVIDER, PILL_BG, PILL_BORDER, TEXT_BRIGHT, TEXT_FAINT, TEXT_LABEL,
};
use scd_native_ui::dialog::{svg_icon, text_mono, text_sans};
use scd_paint::{
    Border, ClipShape, Color, CornerRadii, FontWeight, GradientStop, ImageFit, Layer, LayerKind,
    LayerStyle, LinearGradient, Paint, Point, RadialGradient, Rect, Scene, Shadow, TextAlign,
};

use crate::icons::{APP_ICON_KEY, SetupIcon};
use crate::ui::steps::{StepSpec, push_steps};
use crate::ui::{RAIL_WIDTH, SHELL_RADIUS, WIN_HEIGHT};

const WAVE_BARS: [(f32, f32, f32); 20] = [
    (10.0, 28.0, 18.0),
    (20.0, 18.0, 36.0),
    (30.0, 24.0, 24.0),
    (40.0, 10.0, 48.0),
    (50.0, 20.0, 32.0),
    (60.0, 14.0, 42.0),
    (70.0, 26.0, 22.0),
    (80.0, 8.0, 52.0),
    (90.0, 22.0, 28.0),
    (100.0, 16.0, 38.0),
    (110.0, 28.0, 18.0),
    (120.0, 12.0, 44.0),
    (130.0, 24.0, 24.0),
    (140.0, 18.0, 34.0),
    (150.0, 28.0, 18.0),
    (160.0, 20.0, 30.0),
    (170.0, 30.0, 14.0),
    (180.0, 24.0, 24.0),
    (190.0, 32.0, 10.0),
    (200.0, 28.0, 16.0),
];

pub fn push_left_rail(
    scene: &mut Scene,
    version: &str,
    meta_label: &str,
    steps: &[StepSpec],
    danger: bool,
) {
    let rail_rect = Rect::new(0.0, 0.0, RAIL_WIDTH, WIN_HEIGHT);
    let rail_radii = CornerRadii {
        top_left: SHELL_RADIUS,
        top_right: 0.0,
        bottom_right: 0.0,
        bottom_left: SHELL_RADIUS,
    };
    let (top_tint, glow_core, glow_mid) = if danger {
        (
            Color::rgba(255, 92, 92, 28),
            Color::rgba(255, 92, 92, 82),
            Color::rgba(255, 92, 92, 24),
        )
    } else {
        (
            Color::rgba(255, 85, 0, 26),
            Color::rgba(255, 85, 0, 96),
            Color::rgba(255, 85, 0, 30),
        )
    };

    let mut children = vec![
        Layer::new(
            "rail-bg",
            LayerKind::RoundedRect {
                rect: rail_rect,
                radii: rail_radii,
                fill: Paint::LinearGradient(LinearGradient {
                    start: Point::new(0.5, 0.0),
                    end: Point::new(0.5, 1.0),
                    stops: vec![
                        GradientStop::new(0.0, top_tint),
                        GradientStop::new(0.55, Color::rgba(16, 16, 20, 118)),
                        GradientStop::new(1.0, Color::rgba(10, 10, 14, 168)),
                    ],
                }),
                border: None,
            },
        ),
        Layer::new(
            "rail-glow",
            LayerKind::Ellipse {
                rect: Rect::new(-52.0, -56.0, 276.0, 236.0),
                fill: Paint::RadialGradient(RadialGradient {
                    center: Point::new(0.5, 0.5),
                    radius: 0.5,
                    focal: None,
                    stops: vec![
                        GradientStop::new(0.0, glow_core),
                        GradientStop::new(0.48, glow_mid),
                        GradientStop::new(1.0, Color::TRANSPARENT),
                    ],
                }),
                border: None,
            },
        ),
    ];

    if !danger {
        let wave_y = 228.0;
        let scale_y = 58.0 / 64.0;
        let scale_x = RAIL_WIDTH / 220.0;
        for (idx, &(bx, by, bh)) in WAVE_BARS.iter().enumerate() {
            children.push(Layer::new(
                format!("rail-wave-{idx}"),
                LayerKind::RoundedRect {
                    rect: Rect::new(bx * scale_x, wave_y + by * scale_y, 4.0, bh * scale_y),
                    radii: CornerRadii::uniform(2.0),
                    fill: Paint::Solid(Color::rgba(255, 115, 36, 36).into()),
                    border: None,
                },
            ));
        }
    }

    let mut group = Layer::new(
        "rail-group",
        LayerKind::Group {
            bounds: Some(rail_rect),
            children,
        },
    );
    group.style.clip = Some(ClipShape::RoundedRect {
        rect: rail_rect,
        radii: rail_radii,
    });
    scene.layers.push(group);

    scene.layers.push(Layer::new(
        "rail-divider",
        LayerKind::Rect {
            rect: Rect::new(RAIL_WIDTH - 1.0, 0.0, 1.0, WIN_HEIGHT),
            fill: Paint::Solid(DIVIDER.into()),
            border: None,
        },
    ));

    push_brand(scene, version, meta_label, danger);
    push_steps(scene, steps, danger);
}

fn push_brand(scene: &mut Scene, version: &str, meta_label: &str, danger: bool) {
    let icon_style = LayerStyle {
        opacity: if danger { 0.82 } else { 1.0 },
        shadows: vec![if danger {
            Shadow::new(0.0, 10.0, 22.0, -4.0, Color::rgba(0, 0, 0, 140))
        } else {
            Shadow::new(0.0, 12.0, 24.0, -4.0, Color::rgba(255, 85, 0, 108))
        }],
        ..LayerStyle::default()
    };
    scene.layers.push(
        Layer::new(
            "brand-icon",
            LayerKind::Image {
                rect: Rect::new(22.0, 24.0, 64.0, 64.0),
                key: APP_ICON_KEY.to_owned(),
                fit: ImageFit::Cover,
                radii: CornerRadii::uniform(15.0),
            },
        )
        .with_style(icon_style),
    );
    if danger {
        scene.layers.push(Layer::new(
            "brand-trash-badge",
            LayerKind::Ellipse {
                rect: Rect::new(67.0, 69.0, 24.0, 24.0),
                fill: Paint::Solid(DANGER.into()),
                border: Some(Border::solid(2.0, Color::rgb(22, 22, 28))),
            },
        ));
        scene.layers.push(svg_icon(
            "brand-trash-ic",
            Rect::new(73.0, 75.0, 12.0, 12.0),
            SetupIcon::Trash.key(),
            Color::WHITE,
        ));
    }

    scene.layers.push(text_sans(
        "brand-title",
        crate::DISPLAY_TITLE,
        Rect::new(22.0, 100.0, 180.0, 24.0),
        18.0,
        FontWeight::BOLD,
        TEXT_BRIGHT,
        TextAlign::Left,
    ));

    let ver_label = if version.starts_with('v') {
        version.to_owned()
    } else {
        format!("v{version}")
    };
    let ver_w = (ver_label.chars().count() as f32 * 6.5 + 14.0).clamp(44.0, 86.0);
    let ver_rect = Rect::new(22.0, 134.0, ver_w, 20.0);
    scene.layers.push(Layer::new(
        "brand-ver-pill",
        LayerKind::RoundedRect {
            rect: ver_rect,
            radii: CornerRadii::uniform(5.0),
            fill: Paint::Solid(PILL_BG.into()),
            border: Some(Border::solid(1.0, PILL_BORDER)),
        },
    ));
    scene.layers.push(text_mono(
        "brand-ver-txt",
        &ver_label,
        ver_rect,
        10.5,
        FontWeight::SEMIBOLD,
        TEXT_LABEL,
        TextAlign::Center,
    ));
    scene.layers.push(text_mono(
        "brand-meta-txt",
        meta_label,
        Rect::new(ver_rect.right() + 7.0, 134.0, 180.0 - ver_w, 20.0),
        10.5,
        FontWeight::NORMAL,
        TEXT_FAINT,
        TextAlign::Left,
    ));
}
