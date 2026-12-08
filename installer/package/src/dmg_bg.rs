use scd_native_ui::dialog::theme::{ACCENT, PILL_BORDER, TEXT_BRIGHT, estimate_sans_width};
use scd_native_ui::dialog::{text_mono, text_sans};
use scd_paint::{
    Border, Color, CornerRadii, DashPattern, FontWeight, GradientStop, Layer, LayerKind, LineCap,
    LineJoin, LinearGradient, Paint, PathData, Point, RadialGradient, Rect, Scene, StrokeStyle,
    TextAlign,
};

use crate::{DISPLAY_NAME, strip_v_prefix};

pub const DMG_WIDTH: f32 = 680.0;
pub const DMG_HEIGHT: f32 = 440.0;
pub const DMG_ICON_SIZE: u32 = 104;
pub const DMG_APP_POS: (i32, i32) = (176, 206);
pub const DMG_APPS_POS: (i32, i32) = (504, 206);

const CARD_SIZE: f32 = 148.0;
const CARD_RADIUS: f32 = 24.0;
const PILL_W: f32 = 86.0;
const PILL_H: f32 = 42.0;

pub fn build_dmg_scene(version: &str, scale: f32) -> Scene {
    let mut scene = Scene::new(DMG_WIDTH, DMG_HEIGHT, scale);
    push_backdrop(&mut scene);
    push_wave_lines(&mut scene);
    push_header(&mut scene, version);
    push_drop_cards(&mut scene);
    push_arrow_pill(&mut scene);
    scene.layers.push(text_sans(
        "dmg-footer-hint",
        "Drag SoundCloud to Applications",
        Rect::new(40.0, DMG_HEIGHT - 54.0, DMG_WIDTH - 80.0, 22.0),
        13.0,
        FontWeight::NORMAL,
        Color::rgba(255, 255, 255, 118),
        TextAlign::Center,
    ));
    scene
}

fn push_backdrop(scene: &mut Scene) {
    let bg = linear(
        (0.0, 0.0),
        (0.0, 1.0),
        &[(0.0, Color::rgb(17, 17, 22)), (1.0, Color::rgb(13, 13, 17))],
    );
    scene.layers.push(Layer::new(
        "dmg-bg",
        LayerKind::Rect {
            rect: Rect::new(0.0, 0.0, DMG_WIDTH, DMG_HEIGHT),
            fill: bg,
            border: None,
        },
    ));
    for (id, pos, w, h, (r, g, b), a0, a1) in [
        (
            "dmg-glow-left",
            DMG_APP_POS,
            380.0,
            340.0,
            (255, 85, 0),
            62,
            22,
        ),
        (
            "dmg-glow-right",
            DMG_APPS_POS,
            370.0,
            330.0,
            (56, 138, 255),
            48,
            16,
        ),
    ] {
        let fill = Paint::RadialGradient(RadialGradient {
            center: Point::new(0.5, 0.5),
            radius: 0.5,
            focal: None,
            stops: vec![
                GradientStop::new(0.0, Color::rgba(r, g, b, a0)),
                GradientStop::new(0.48, Color::rgba(r, g, b, a1)),
                GradientStop::new(1.0, Color::TRANSPARENT),
            ],
        });
        scene.layers.push(Layer::new(
            id,
            LayerKind::Ellipse {
                rect: centered(pos, w, h),
                fill,
                border: None,
            },
        ));
    }
}

fn push_wave_lines(scene: &mut Scene) {
    let stops = [
        (0.0, Color::TRANSPARENT),
        (0.28, Color::rgba(255, 110, 42, 46)),
        (0.52, Color::rgba(255, 145, 90, 38)),
        (0.76, Color::rgba(110, 175, 255, 36)),
        (1.0, Color::TRANSPARENT),
    ];
    let paint = linear((0.0, 0.5), (1.0, 0.5), &stops);
    let upper = PathData::new()
        .move_to(24.0, 226.0)
        .cubic_to(170.0, 206.0, 260.0, 250.0, 360.0, 224.0)
        .cubic_to(460.0, 198.0, 560.0, 232.0, 656.0, 214.0);
    let lower = PathData::new()
        .move_to(24.0, 238.0)
        .cubic_to(185.0, 220.0, 275.0, 264.0, 372.0, 236.0)
        .cubic_to(472.0, 208.0, 565.0, 242.0, 656.0, 226.0);
    push_stroke(scene, "dmg-wave-1", upper, 1.4, paint.clone());
    push_stroke(scene, "dmg-wave-2", lower, 1.0, paint);
}

fn push_header(scene: &mut Scene, version: &str) {
    let badge = format!("v{}", strip_v_prefix(version));
    let title_w = estimate_sans_width(DISPLAY_NAME, 16.5) + 4.0;
    let badge_w = (badge.len() as f32 * 7.2 + 16.0).max(52.0);
    let x = ((DMG_WIDTH - (title_w + 8.0 + badge_w)) * 0.5).round();
    let badge_rect = Rect::new(x + title_w + 8.0, 31.0, badge_w, 22.0);
    let title_rect = Rect::new(x, 30.0, title_w, 24.0);
    let title = text_sans(
        "dmg-title",
        DISPLAY_NAME,
        title_rect,
        16.5,
        FontWeight::SEMIBOLD,
        TEXT_BRIGHT,
        TextAlign::Left,
    );
    let ver = text_mono(
        "dmg-ver-text",
        badge,
        badge_rect,
        11.0,
        FontWeight::MEDIUM,
        Color::rgba(255, 255, 255, 168),
        TextAlign::Center,
    );
    scene.layers.push(title);
    push_rounded(
        scene,
        "dmg-ver-pill",
        badge_rect,
        6.0,
        Paint::Solid(Color::rgba(255, 255, 255, 14).into()),
        Border::solid(1.0, PILL_BORDER),
    );
    scene.layers.push(ver);
}

fn push_drop_cards(scene: &mut Scene) {
    let solid = Border::solid(1.0, Color::rgba(255, 255, 255, 28));
    let dashed = Border::dashed(
        1.2,
        Color::rgba(116, 174, 255, 96),
        DashPattern::new(vec![4.5, 4.0], 0.0),
    );
    for (id, pos, bg, border) in [
        (
            "dmg-card-app",
            DMG_APP_POS,
            Color::rgba(255, 255, 255, 7),
            solid,
        ),
        (
            "dmg-card-apps",
            DMG_APPS_POS,
            Color::rgba(56, 138, 255, 11),
            dashed,
        ),
    ] {
        push_rounded(
            scene,
            id,
            centered(pos, CARD_SIZE, CARD_SIZE),
            CARD_RADIUS,
            Paint::Solid(bg.into()),
            border,
        );
    }
}

fn push_arrow_pill(scene: &mut Scene) {
    let (cx, cy) = (DMG_WIDTH * 0.5, DMG_APP_POS.1 as f32);
    let pill_stops = [
        (0.0, Color::rgba(54, 30, 18, 210)),
        (1.0, Color::rgba(30, 31, 38, 215)),
    ];
    push_rounded(
        scene,
        "dmg-arrow-pill",
        Rect::new(cx - PILL_W * 0.5, cy - PILL_H * 0.5, PILL_W, PILL_H),
        PILL_H * 0.5,
        linear((0.0, 0.5), (1.0, 0.5), &pill_stops),
        Border::solid(1.0, Color::rgba(255, 255, 255, 34)),
    );
    let shaft_stops = [
        (0.0, ACCENT.with_alpha(0.25)),
        (0.45, ACCENT),
        (1.0, TEXT_BRIGHT),
    ];
    let shaft = PathData::new()
        .move_to(cx - 19.0, cy)
        .line_to(cx + 17.0, cy);
    let head = PathData::new()
        .move_to(cx + 10.0, cy - 7.0)
        .line_to(cx + 18.0, cy)
        .line_to(cx + 10.0, cy + 7.0);
    push_stroke(
        scene,
        "dmg-arrow-shaft",
        shaft,
        2.4,
        linear((0.0, 0.5), (1.0, 0.5), &shaft_stops),
    );
    push_stroke(
        scene,
        "dmg-arrow-head",
        head,
        2.4,
        Paint::Solid(TEXT_BRIGHT.into()),
    );
}

fn centered(pos: (i32, i32), w: f32, h: f32) -> Rect {
    Rect::new(pos.0 as f32 - w * 0.5, pos.1 as f32 - h * 0.5, w, h)
}

fn linear(start: (f32, f32), end: (f32, f32), stops: &[(f32, Color)]) -> Paint {
    Paint::LinearGradient(LinearGradient {
        start: Point::new(start.0, start.1),
        end: Point::new(end.0, end.1),
        stops: stops
            .iter()
            .map(|&(t, c)| GradientStop::new(t, c))
            .collect(),
    })
}

fn push_rounded(scene: &mut Scene, id: &str, rect: Rect, radius: f32, fill: Paint, border: Border) {
    scene.layers.push(Layer::new(
        id,
        LayerKind::RoundedRect {
            rect,
            radii: CornerRadii::uniform(radius),
            fill,
            border: Some(border),
        },
    ));
}

fn push_stroke(scene: &mut Scene, id: &str, path: PathData, width: f32, paint: Paint) {
    let stroke = StrokeStyle {
        width,
        paint,
        cap: LineCap::Round,
        join: LineJoin::Round,
        dash: None,
    };
    scene.layers.push(Layer::new(
        id,
        LayerKind::Path {
            path,
            fill: Paint::None,
            stroke: Some(stroke),
        },
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_1x_and_2x_dmg_scenes() {
        let s1 = build_dmg_scene("9.2.0", 1.0);
        let s2 = build_dmg_scene("9.2.0", 2.0);
        assert_eq!(
            (s1.size.width, s1.size.height, s1.scale),
            (680.0, 440.0, 1.0)
        );
        assert_eq!(
            (s2.size.width, s2.size.height, s2.scale),
            (680.0, 440.0, 2.0)
        );
        assert!(!s1.layers.is_empty());
    }
}
