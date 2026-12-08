use scd_paint::{
    Border, ClipShape, Color, CornerRadii, DashPattern, GradientStop, Layer, LayerKind, LayerStyle,
    LinearGradient, Paint, Point, RadialGradient, Rect, Scene, StrokeStyle,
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
    let chrome = &layout.chrome;
    let bounds = chrome.chassis_rect;
    let radii = chrome.chassis_radii;

    let (top, bot) = if model.click_through {
        (dc.ct_top, dc.ct_bot)
    } else if model.mode == MiniPlayerMode::Game {
        (dc.game_top, dc.game_bot)
    } else {
        (dc.chassis_top, dc.chassis_bot)
    };

    let fill = chrome.chassis_fill.clone().unwrap_or_else(|| {
        Paint::LinearGradient(LinearGradient {
            start: Point::new(0.0, 0.0),
            end: Point::new(0.0, 1.0),
            stops: vec![GradientStop::new(0.0, top), GradientStop::new(1.0, bot)],
        })
    });

    let chassis_style = LayerStyle {
        opacity: if model.click_through && chrome.chassis_fill.is_some() {
            0.78
        } else {
            1.0
        },
        shadows: chrome.chassis_shadows.clone(),
        glows: chrome.chassis_glows.clone(),
        ..LayerStyle::default()
    };

    let chassis_kind = if let Some(path) = &chrome.chassis_path {
        LayerKind::Path {
            path: path.clone(),
            fill,
            stroke: chrome.chassis_border.as_ref().map(|b| StrokeStyle {
                width: b.width,
                paint: b.paint.clone(),
                cap: scd_paint::LineCap::Round,
                join: scd_paint::LineJoin::Round,
                dash: b.dash.clone(),
            }),
        }
    } else {
        LayerKind::RoundedRect {
            rect: bounds,
            radii,
            fill,
            border: None,
        }
    };
    let mut under = Vec::with_capacity(2 + layout.decor_under.len());
    under.push(Layer::new("decor-chassis", chassis_kind).with_style(chassis_style));

    if chrome.show_aura
        && matches!(
            layout.variant,
            LayoutVariant::Normal | LayoutVariant::GameFull
        )
        && model.logged_in
        && model.track.is_some()
        && !model.click_through
        && model.perf_mode != scd_settings::PerfMode::Light
    {
        let aura_primary = model.aura_color.unwrap_or(Color::rgb(235, 64, 52));
        let aura_rect = Rect::new(bounds.x - 24.0, bounds.y - 36.0, 215.0, 140.0);
        let clip = match &chrome.chassis_path {
            Some(path) => ClipShape::Path(path.clone()),
            None => ClipShape::RoundedRect {
                rect: bounds,
                radii,
            },
        };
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
            clip: Some(clip),
            ..LayerStyle::default()
        };
        under.push(aura);
    }

    for extra in &layout.decor_under {
        under.push(extra.layer.clone());
    }
    scene.layers.push(Layer::new(
        "decor-backdrop",
        LayerKind::Group {
            bounds: Some(Rect::new(0.0, 0.0, scene.size.width, scene.size.height)),
            children: under,
        },
    ));
}

pub(crate) fn push_chrome_over(
    scene: &mut Scene,
    layout: &MiniPlayerLayout,
    model: &MiniPlayerModel,
    dc: &DeckColors,
) {
    let chrome = &layout.chrome;
    let bounds = chrome.chassis_rect;
    let r = layout.corner_radius;

    if model.click_through {
        let rim_rect = Rect::new(
            bounds.x + 0.75,
            bounds.y + 0.75,
            (bounds.width - 1.5).max(0.0),
            (bounds.height - 1.5).max(0.0),
        );
        scene.layers.push(Layer::new(
            "decor-ct-rim",
            LayerKind::RoundedRect {
                rect: rim_rect,
                radii: inset_radii(chrome.chassis_radii, 0.75),
                fill: Paint::None,
                border: Some(Border::dashed(
                    1.5,
                    dc.ct_amber,
                    DashPattern::new(vec![4.5, 3.5], 0.0),
                )),
            },
        ));
    } else if chrome.chassis_path.is_none() {
        if let Some(custom_border) = &chrome.chassis_border {
            let half = custom_border.width * 0.5;
            let rim_rect = Rect::new(
                bounds.x + half,
                bounds.y + half,
                (bounds.width - custom_border.width).max(0.0),
                (bounds.height - custom_border.width).max(0.0),
            );
            scene.layers.push(Layer::new(
                "decor-rim",
                LayerKind::RoundedRect {
                    rect: rim_rect,
                    radii: inset_radii(chrome.chassis_radii, half),
                    fill: Paint::None,
                    border: Some(custom_border.clone()),
                },
            ));
        } else if chrome.show_default_rim {
            let rim_rect = Rect::new(
                bounds.x + 0.5,
                bounds.y + 0.5,
                (bounds.width - 1.0).max(0.0),
                (bounds.height - 1.0).max(0.0),
            );
            scene.layers.push(Layer::new(
                "decor-rim",
                LayerKind::RoundedRect {
                    rect: rim_rect,
                    radii: inset_radii(chrome.chassis_radii, 0.5),
                    fill: Paint::None,
                    border: Some(Border::solid(1.0, dc.rim)),
                },
            ));
        }
        if chrome.show_top_sheen {
            let inset = (r * 0.75).max(14.0);
            scene.layers.push(Layer::new(
                "decor-top-sheen",
                LayerKind::Rect {
                    rect: Rect::new(
                        bounds.x + inset,
                        bounds.y + 0.5,
                        (bounds.width - inset * 2.0).max(0.0),
                        1.0,
                    ),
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

    for extra in &layout.decor_over {
        scene.layers.push(extra.layer.clone());
    }
}

fn inset_radii(r: CornerRadii, delta: f32) -> CornerRadii {
    CornerRadii::per_corner(
        (r.top_left - delta).max(0.0),
        (r.top_right - delta).max(0.0),
        (r.bottom_right - delta).max(0.0),
        (r.bottom_left - delta).max(0.0),
    )
}
