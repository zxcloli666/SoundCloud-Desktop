use tiny_skia::{
    FilterQuality, GradientStop as SkiaStop, LinearGradient as SkiaLinear, Paint as SkiaPaint,
    Pattern, Pixmap, RadialGradient as SkiaRadial, SpreadMode, Stroke, StrokeDash, Transform,
};

use crate::assets::ImageCache;
use crate::color::{ColorResolver, Paint};
use crate::geom::Rect;
use crate::style::{Border, DashPattern, LineCap, LineJoin, StrokeStyle};

pub fn build_skia_paint<'a>(
    paint: &Paint,
    bounds: Rect,
    resolver: &dyn ColorResolver,
    cache: &'a mut ImageCache,
    scale: f32,
    owned_pixmap: &'a mut Option<std::sync::Arc<Pixmap>>,
) -> Option<SkiaPaint<'a>> {
    match paint {
        Paint::None => None,
        Paint::Solid(c) => {
            let mut p = SkiaPaint {
                anti_alias: true,
                ..SkiaPaint::default()
            };
            p.set_color(c.resolve(resolver).to_skia());
            Some(p)
        }
        Paint::LinearGradient(g) => {
            let stops: Vec<SkiaStop> = g
                .stops
                .iter()
                .map(|s| SkiaStop::new(s.offset, s.color.resolve(resolver).to_skia()))
                .collect();
            let start = tiny_skia::Point::from_xy(
                bounds.x + g.start.x * bounds.width,
                bounds.y + g.start.y * bounds.height,
            );
            let end = tiny_skia::Point::from_xy(
                bounds.x + g.end.x * bounds.width,
                bounds.y + g.end.y * bounds.height,
            );
            let shader =
                SkiaLinear::new(start, end, stops, SpreadMode::Pad, Transform::identity())?;
            Some(SkiaPaint {
                shader,
                anti_alias: true,
                ..SkiaPaint::default()
            })
        }
        Paint::RadialGradient(g) => {
            let stops: Vec<SkiaStop> = g
                .stops
                .iter()
                .map(|s| SkiaStop::new(s.offset, s.color.resolve(resolver).to_skia()))
                .collect();
            let center = tiny_skia::Point::from_xy(
                bounds.x + g.center.x * bounds.width,
                bounds.y + g.center.y * bounds.height,
            );
            let focal = g
                .focal
                .map(|f| {
                    tiny_skia::Point::from_xy(
                        bounds.x + f.x * bounds.width,
                        bounds.y + f.y * bounds.height,
                    )
                })
                .unwrap_or(center);
            let radius = (g.radius * bounds.width.max(bounds.height)).max(0.5);
            let shader = SkiaRadial::new(
                focal,
                0.0,
                center,
                radius,
                stops,
                SpreadMode::Pad,
                Transform::identity(),
            )?;
            Some(SkiaPaint {
                shader,
                anti_alias: true,
                ..SkiaPaint::default()
            })
        }
        Paint::Image(fill) => {
            let w = (bounds.width * scale).round().max(1.0) as u32;
            let h = (bounds.height * scale).round().max(1.0) as u32;
            let pm = cache.get_image_pixmap(&fill.key, w, h, fill.fit)?;
            *owned_pixmap = Some(pm);
            let pm_ref = owned_pixmap.as_deref()?.as_ref();
            let tf = Transform::from_translate(bounds.x, bounds.y)
                .pre_scale(bounds.width / w as f32, bounds.height / h as f32);
            let shader = Pattern::new(
                pm_ref,
                SpreadMode::Pad,
                FilterQuality::Bilinear,
                fill.opacity.clamp(0.0, 1.0),
                tf,
            );
            Some(SkiaPaint {
                shader,
                anti_alias: true,
                ..SkiaPaint::default()
            })
        }
    }
}

pub fn border_to_stroke(border: &Border) -> Stroke {
    Stroke {
        width: border.width,
        dash: dash_to_skia(border.dash.as_ref()),
        ..Stroke::default()
    }
}

pub fn style_to_stroke(style: &StrokeStyle) -> Stroke {
    Stroke {
        width: style.width,
        line_cap: match style.cap {
            LineCap::Butt => tiny_skia::LineCap::Butt,
            LineCap::Round => tiny_skia::LineCap::Round,
            LineCap::Square => tiny_skia::LineCap::Square,
        },
        line_join: match style.join {
            LineJoin::Miter => tiny_skia::LineJoin::Miter,
            LineJoin::Round => tiny_skia::LineJoin::Round,
            LineJoin::Bevel => tiny_skia::LineJoin::Bevel,
        },
        dash: dash_to_skia(style.dash.as_ref()),
        ..Stroke::default()
    }
}

fn dash_to_skia(dash: Option<&DashPattern>) -> Option<StrokeDash> {
    let d = dash?;
    StrokeDash::new(d.intervals.clone(), d.phase)
}
