use scd_paint::{
    Border, ClipShape, Color, CornerRadii, DashPattern, GradientStop, Layer, LayerKind, LayerStyle,
    LinearGradient, Paint, Point, RadialGradient, Rect, Scene,
};

use crate::model::{MiniPlayerMode, MiniPlayerModel};
use crate::scene::colors::DeckColors;
use crate::slots::{LayoutVariant, MiniPlayerLayout};

pub(crate) fn push_chrome_under(
    scene: &mut Scene,
    layout: &MiniPlayerLayout,
    model: &MiniPlayerModel,
    dc: &DeckColors,
    accent: Color,
) {
    let w = layout.size.width;
    let h = layout.size.height;
    let r = layout.corner_radius;
    let bounds = Rect::new(0.0, 0.0, w, h);
    let radii = CornerRadii::uniform(r);

    let (top, bot) = if model.click_through {
        (dc.ct_top, dc.ct_bot)
    } else if model.mode == MiniPlayerMode::Game {
        (dc.game_top, dc.game_bot)
    } else {
        (dc.chassis_top, dc.chassis_bot)
    };

    scene.layers.push(Layer::new(
        "decor-chassis",
        LayerKind::RoundedRect {
            rect: bounds,
            radii,
            fill: Paint::LinearGradient(LinearGradient {
                start: Point::new(0.0, 0.0),
                end: Point::new(0.0, 1.0),
                stops: vec![GradientStop::new(0.0, top), GradientStop::new(1.0, bot)],
            }),
            border: None,
        },
    ));

    if matches!(
        layout.variant,
        LayoutVariant::Normal | LayoutVariant::GameFull
    ) && model.logged_in
        && model.track.is_some()
        && !model.click_through
        && model.perf_mode != scd_settings::PerfMode::Light
    {
        let aura_primary = model.aura_color.unwrap_or(Color::rgb(235, 64, 52));
        let aura_rect = Rect::new(-24.0, -36.0, 215.0, 140.0);
        let mut aura = Layer::new(
            "decor-aura",
            LayerKind::Ellipse {
                rect: aura_rect,
                fill: Paint::RadialGradient(RadialGradient {
                    center: Point::new(0.5, 0.5),
                    radius: 0.5,
                    focal: None,
                    stops: vec![
                        GradientStop::new(0.0, aura_primary.with_alpha(0.58)),
                        GradientStop::new(0.45, accent.with_alpha(0.24)),
                        GradientStop::new(0.72, Color::TRANSPARENT),
                    ],
                }),
                border: None,
            },
        );
        aura.style = LayerStyle {
            opacity: 0.48,
            blur: 22.0,
            clip: Some(ClipShape::RoundedRect {
                rect: bounds,
                radii,
            }),
            ..LayerStyle::default()
        };
        scene.layers.push(aura);
    }

    for extra in &layout.decor_under {
        scene.layers.push(extra.layer.clone());
    }
}

pub(crate) fn push_chrome_over(
    scene: &mut Scene,
    layout: &MiniPlayerLayout,
    model: &MiniPlayerModel,
    dc: &DeckColors,
) {
    let w = layout.size.width;
    let h = layout.size.height;
    let r = layout.corner_radius;

    for extra in &layout.decor_over {
        scene.layers.push(extra.layer.clone());
    }

    if model.click_through {
        let rim_rect = Rect::new(0.75, 0.75, w - 1.5, h - 1.5);
        scene.layers.push(Layer::new(
            "decor-ct-rim",
            LayerKind::RoundedRect {
                rect: rim_rect,
                radii: CornerRadii::uniform((r - 0.75).max(0.0)),
                fill: Paint::None,
                border: Some(Border::dashed(
                    1.5,
                    dc.ct_amber,
                    DashPattern::new(vec![4.5, 3.5], 0.0),
                )),
            },
        ));
    } else {
        let rim_rect = Rect::new(0.5, 0.5, w - 1.0, h - 1.0);
        scene.layers.push(Layer::new(
            "decor-rim",
            LayerKind::RoundedRect {
                rect: rim_rect,
                radii: CornerRadii::uniform((r - 0.5).max(0.0)),
                fill: Paint::None,
                border: Some(Border::solid(1.0, dc.rim)),
            },
        ));
        scene.layers.push(Layer::new(
            "decor-top-sheen",
            LayerKind::Rect {
                rect: Rect::new(14.0, 0.5, (w - 28.0).max(0.0), 1.0),
                fill: Paint::LinearGradient(LinearGradient {
                    start: Point::new(0.0, 0.5),
                    end: Point::new(1.0, 0.5),
                    stops: vec![
                        GradientStop::new(0.0, Color::TRANSPARENT),
                        GradientStop::new(0.5, dc.sheen),
                        GradientStop::new(1.0, Color::TRANSPARENT),
                    ],
                }),
                border: None,
            },
        ));
    }
}
