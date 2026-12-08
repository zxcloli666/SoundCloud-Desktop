use scd_native_ui::ThemeTokens;
use scd_paint::{
    Border, ClipShape, Color, ColorRef, ColorRole, CornerRadii, DashPattern, Glow, GradientStop,
    ImageFill, ImageFit, LineCap, LineJoin, LinearGradient, Paint, Palette, PathCommand, PathData,
    Point, RadialGradient, Rect, Shadow, StrokeStyle,
};
use scd_themes::mini_player::{
    BorderSpec, ClipSpec, ComplexPaintSpec, DashSpec, GlowSpec, ImageFitSpec, LineCapSpec,
    LineJoinSpec, MiniPlayerTheme, PaintSpec, ParsedColor, PathCmd, RadiiSpec, RectSpec,
    ShadowSpec, StrokeSpec, parse_color_spec,
};

use crate::model::MiniPlayerModel;

pub fn build_theme_palette(
    tokens: &ThemeTokens,
    model: &MiniPlayerModel,
    theme: Option<&MiniPlayerTheme>,
) -> Palette {
    let mut pal = tokens.to_palette();
    let cover = model.aura_color.unwrap_or(tokens.accent);
    let cover_muted = model
        .aura_secondary
        .unwrap_or_else(|| cover.with_alpha(0.55));
    pal.cover = cover;
    pal.cover_muted = cover_muted;
    pal.named.insert("ink".to_owned(), tokens.ink);
    pal.named.insert("paper".to_owned(), tokens.paper);
    pal.named.insert("shade".to_owned(), tokens.shade);
    pal.named.insert("accent-hi".to_owned(), tokens.accent_hi);
    pal.named
        .insert("accent-contrast".to_owned(), tokens.accent_contrast);
    pal.named.insert("ok".to_owned(), tokens.ok);
    pal.named.insert("warn".to_owned(), tokens.warn);
    pal.named.insert("bad".to_owned(), tokens.bad);

    if let Some(t) = theme {
        for (name, hex) in &t.palette {
            if let Ok(c) = Color::from_hex(hex) {
                pal.named.insert(format!("palette.{name}"), c);
            }
        }
    }
    pal
}

pub(crate) fn to_color_ref(raw: &str, pal: &Palette) -> ColorRef {
    let Ok(parsed) = parse_color_spec(raw) else {
        return ColorRef::Solid(pal.text);
    };
    match parsed {
        ParsedColor::Rgba(r, g, b, a) => ColorRef::Solid(Color::rgba(r, g, b, a)),
        ParsedColor::Role { name, alpha } => {
            let role = match name.as_str() {
                "accent" => ColorRole::Accent,
                "cover" => ColorRole::Cover,
                "cover-muted" => ColorRole::CoverMuted,
                "background" => ColorRole::Background,
                "surface" => ColorRole::Surface,
                "text" => ColorRole::Text,
                "text-muted" => ColorRole::TextMuted,
                "border" => ColorRole::Border,
                other => ColorRole::Named(other.to_owned()),
            };
            match alpha {
                Some(a) => ColorRef::RoleAlpha(role, a),
                None => ColorRef::Role(role),
            }
        }
        ParsedColor::PaletteKey { name, alpha } => {
            let role = ColorRole::Named(format!("palette.{name}"));
            match alpha {
                Some(a) => ColorRef::RoleAlpha(role, a),
                None => ColorRef::Role(role),
            }
        }
    }
}

pub(crate) fn to_color(raw: &str, pal: &Palette) -> Color {
    to_color_ref(raw, pal).resolve(pal)
}

pub(crate) fn to_paint(spec: &PaintSpec, pal: &Palette, asset_prefix: &str) -> Paint {
    match spec {
        PaintSpec::Color(c) => Paint::Solid(to_color_ref(c, pal)),
        PaintSpec::Complex(ComplexPaintSpec::None) => Paint::None,
        PaintSpec::Complex(ComplexPaintSpec::Solid { color }) => {
            Paint::Solid(to_color_ref(color, pal))
        }
        PaintSpec::Complex(ComplexPaintSpec::Linear { start, end, stops }) => {
            Paint::LinearGradient(LinearGradient {
                start: Point::new(start[0], start[1]),
                end: Point::new(end[0], end[1]),
                stops: stops
                    .iter()
                    .map(|s| GradientStop::new(s.offset, to_color_ref(&s.color, pal)))
                    .collect(),
            })
        }
        PaintSpec::Complex(ComplexPaintSpec::Radial {
            center,
            radius,
            focal,
            stops,
        }) => Paint::RadialGradient(RadialGradient {
            center: Point::new(center[0], center[1]),
            radius: *radius,
            focal: focal.map(|f| Point::new(f[0], f[1])),
            stops: stops
                .iter()
                .map(|s| GradientStop::new(s.offset, to_color_ref(&s.color, pal)))
                .collect(),
        }),
        PaintSpec::Complex(ComplexPaintSpec::Image {
            asset,
            fit,
            opacity,
        }) => Paint::Image(ImageFill {
            key: format!("{asset_prefix}{asset}"),
            fit: to_image_fit(*fit),
            opacity: opacity.unwrap_or(1.0),
        }),
    }
}

pub(crate) fn to_image_fit(fit: ImageFitSpec) -> ImageFit {
    match fit {
        ImageFitSpec::Cover => ImageFit::Cover,
        ImageFitSpec::Contain => ImageFit::Contain,
        ImageFitSpec::Fill => ImageFit::Fill,
    }
}

pub(crate) fn to_border(spec: &BorderSpec, pal: &Palette, asset_prefix: &str) -> Border {
    Border {
        width: spec.width,
        paint: to_paint(&spec.paint, pal, asset_prefix),
        dash: spec.dash.as_ref().map(to_dash),
    }
}

pub(crate) fn to_stroke(spec: &StrokeSpec, pal: &Palette, asset_prefix: &str) -> StrokeStyle {
    StrokeStyle {
        width: spec.width,
        paint: to_paint(&spec.paint, pal, asset_prefix),
        cap: match spec.cap {
            LineCapSpec::Butt => LineCap::Butt,
            LineCapSpec::Round => LineCap::Round,
            LineCapSpec::Square => LineCap::Square,
        },
        join: match spec.join {
            LineJoinSpec::Miter => LineJoin::Miter,
            LineJoinSpec::Round => LineJoin::Round,
            LineJoinSpec::Bevel => LineJoin::Bevel,
        },
        dash: spec.dash.as_ref().map(to_dash),
    }
}

pub(crate) fn to_dash(spec: &DashSpec) -> DashPattern {
    DashPattern::new(spec.intervals.clone(), spec.phase)
}

pub(crate) fn to_shadows(specs: &[ShadowSpec], pal: &Palette) -> Vec<Shadow> {
    specs
        .iter()
        .map(|s| {
            Shadow::new(
                s.offset_x,
                s.offset_y,
                s.blur,
                s.spread,
                to_color_ref(&s.color, pal),
            )
        })
        .collect()
}

pub(crate) fn to_glows(specs: &[GlowSpec], pal: &Palette) -> Vec<Glow> {
    specs
        .iter()
        .map(|g| Glow::new(g.radius, g.spread, to_color_ref(&g.color, pal)))
        .collect()
}

pub(crate) fn to_radii(spec: &RadiiSpec) -> CornerRadii {
    let [tl, tr, br, bl] = spec.corners();
    CornerRadii::per_corner(tl, tr, br, bl)
}

pub(crate) fn to_rect(spec: RectSpec, dx: f32, dy: f32) -> Rect {
    Rect::new(spec.x + dx, spec.y + dy, spec.width, spec.height)
}

pub(crate) fn to_path(cmds: &[PathCmd], dx: f32, dy: f32) -> PathData {
    let commands = cmds
        .iter()
        .map(|c| match *c {
            PathCmd::Move { x, y } => PathCommand::MoveTo(Point::new(x + dx, y + dy)),
            PathCmd::Line { x, y } => PathCommand::LineTo(Point::new(x + dx, y + dy)),
            PathCmd::Quad { cx, cy, x, y } => {
                PathCommand::QuadTo(Point::new(cx + dx, cy + dy), Point::new(x + dx, y + dy))
            }
            PathCmd::Cubic {
                c1x,
                c1y,
                c2x,
                c2y,
                x,
                y,
            } => PathCommand::CubicTo(
                Point::new(c1x + dx, c1y + dy),
                Point::new(c2x + dx, c2y + dy),
                Point::new(x + dx, y + dy),
            ),
            PathCmd::Close => PathCommand::Close,
        })
        .collect();
    PathData { commands }
}

pub(crate) fn to_clip(spec: &ClipSpec, chassis_clip: &ClipShape, dx: f32, dy: f32) -> ClipShape {
    match spec {
        ClipSpec::Chassis => chassis_clip.clone(),
        ClipSpec::Rect { rect } => ClipShape::Rect(to_rect(*rect, dx, dy)),
        ClipSpec::RoundedRect { rect, radius } => ClipShape::RoundedRect {
            rect: to_rect(*rect, dx, dy),
            radii: to_radii(radius),
        },
        ClipSpec::Path { commands } => ClipShape::Path(to_path(commands, dx, dy)),
    }
}
