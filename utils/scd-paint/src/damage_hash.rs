use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use tiny_skia::Transform;

use crate::assets::ImageCache;
use crate::color::{Color, ColorRef, ColorResolver, Paint};
use crate::geom::Rect;
use crate::scene::{Layer, LayerKind, Scene};
use crate::style::{Border, Glow, Shadow, StrokeStyle};

pub(crate) fn hash_scene_header(scene: &Scene, resolver: &dyn ColorResolver) -> u64 {
    let mut h = DefaultHasher::new();
    scene.size.width.to_bits().hash(&mut h);
    scene.size.height.to_bits().hash(&mut h);
    scene.scale.to_bits().hash(&mut h);
    if let Some(bg) = &scene.background {
        (true, bg.resolve(resolver)).hash(&mut h);
    } else {
        false.hash(&mut h);
    }
    h.finish()
}

pub(crate) fn hash_transform(tf: Transform, h: &mut DefaultHasher) {
    tf.sx.to_bits().hash(h);
    tf.kx.to_bits().hash(h);
    tf.ky.to_bits().hash(h);
    tf.sy.to_bits().hash(h);
    tf.tx.to_bits().hash(h);
    tf.ty.to_bits().hash(h);
}

pub(crate) fn hash_shadow(sh: &Shadow, resolver: &dyn ColorResolver, h: &mut DefaultHasher) {
    sh.offset_x.to_bits().hash(h);
    sh.offset_y.to_bits().hash(h);
    sh.blur.to_bits().hash(h);
    sh.spread.to_bits().hash(h);
    sh.color.resolve(resolver).hash(h);
}

pub(crate) fn hash_glow(gl: &Glow, resolver: &dyn ColorResolver, h: &mut DefaultHasher) {
    gl.radius.to_bits().hash(h);
    gl.spread.to_bits().hash(h);
    gl.color.resolve(resolver).hash(h);
}

pub(crate) fn effect_padding(layer: &Layer) -> f32 {
    let mut pad = layer.style.blur * 3.0;
    for sh in &layer.style.shadows {
        let reach =
            sh.offset_x.abs().max(sh.offset_y.abs()) + sh.blur * 2.0 + sh.spread.abs() + 2.0;
        pad = pad.max(reach);
    }
    for gl in &layer.style.glows {
        let reach = gl.radius * 2.0 + gl.spread.abs() + 2.0;
        pad = pad.max(reach);
    }
    match &layer.kind {
        LayerKind::Rect {
            border: Some(b), ..
        }
        | LayerKind::RoundedRect {
            border: Some(b), ..
        }
        | LayerKind::Ellipse {
            border: Some(b), ..
        } => pad = pad.max(b.width),
        LayerKind::Path {
            stroke: Some(s), ..
        } => pad = pad.max(s.width),
        _ => {}
    }
    pad
}

pub(crate) fn hash_kind(
    kind: &LayerKind,
    resolver: &dyn ColorResolver,
    cache: &ImageCache,
    h: &mut DefaultHasher,
) {
    match kind {
        LayerKind::Rect { rect, fill, border } => {
            0u8.hash(h);
            hash_rect(*rect, h);
            hash_paint(fill, resolver, cache, h);
            hash_border(border, resolver, cache, h);
        }
        LayerKind::RoundedRect {
            rect,
            radii,
            fill,
            border,
        } => {
            1u8.hash(h);
            hash_rect(*rect, h);
            (
                radii.top_left.to_bits(),
                radii.top_right.to_bits(),
                radii.bottom_right.to_bits(),
                radii.bottom_left.to_bits(),
            )
                .hash(h);
            hash_paint(fill, resolver, cache, h);
            hash_border(border, resolver, cache, h);
        }
        LayerKind::Ellipse { rect, fill, border } => {
            2u8.hash(h);
            hash_rect(*rect, h);
            hash_paint(fill, resolver, cache, h);
            hash_border(border, resolver, cache, h);
        }
        LayerKind::Path { path, fill, stroke } => {
            3u8.hash(h);
            crate::cache_keys::hash_path_data(path, h);
            hash_paint(fill, resolver, cache, h);
            hash_stroke(stroke, resolver, cache, h);
        }
        LayerKind::Text(t) => {
            let c: Color = t.color.resolve(resolver);
            4u8.hash(h);
            hash_rect(t.rect, h);
            (
                &t.text,
                &t.font,
                t.size.to_bits(),
                t.weight,
                t.italic,
                t.letter_spacing.to_bits(),
                t.line_height.map(f32::to_bits),
                t.align,
                t.max_lines,
                t.overflow,
                c,
            )
                .hash(h);
        }
        LayerKind::Image {
            rect,
            key,
            fit,
            radii,
        } => {
            5u8.hash(h);
            hash_rect(*rect, h);
            (
                key,
                fit,
                cache.key_revision(key),
                radii.top_left.to_bits(),
                radii.top_right.to_bits(),
                radii.bottom_right.to_bits(),
                radii.bottom_left.to_bits(),
            )
                .hash(h);
        }
        LayerKind::Svg {
            rect,
            key,
            tint,
            fit,
        } => {
            let tc = tint.as_ref().map(|c: &ColorRef| c.resolve(resolver));
            6u8.hash(h);
            hash_rect(*rect, h);
            (key, fit, tc, cache.key_revision(key)).hash(h);
        }
        LayerKind::Group { bounds, children } => {
            (7u8, bounds.is_some(), children.len()).hash(h);
        }
    }
}

pub(crate) fn hash_rect(rect: Rect, h: &mut DefaultHasher) {
    (
        rect.x.to_bits(),
        rect.y.to_bits(),
        rect.width.to_bits(),
        rect.height.to_bits(),
    )
        .hash(h);
}

pub(crate) fn hash_paint(
    paint: &Paint,
    resolver: &dyn ColorResolver,
    cache: &ImageCache,
    h: &mut DefaultHasher,
) {
    match paint {
        Paint::None => 0u8.hash(h),
        Paint::Solid(c) => (1u8, c.resolve(resolver)).hash(h),
        Paint::LinearGradient(g) => {
            2u8.hash(h);
            (
                g.start.x.to_bits(),
                g.start.y.to_bits(),
                g.end.x.to_bits(),
                g.end.y.to_bits(),
            )
                .hash(h);
            for s in &g.stops {
                (s.offset.to_bits(), s.color.resolve(resolver)).hash(h);
            }
        }
        Paint::RadialGradient(g) => {
            3u8.hash(h);
            (
                g.center.x.to_bits(),
                g.center.y.to_bits(),
                g.radius.to_bits(),
                g.focal.map(|p| (p.x.to_bits(), p.y.to_bits())),
            )
                .hash(h);
            for s in &g.stops {
                (s.offset.to_bits(), s.color.resolve(resolver)).hash(h);
            }
        }
        Paint::Image(img) => {
            (
                4u8,
                &img.key,
                img.fit,
                img.opacity.to_bits(),
                cache.key_revision(&img.key),
            )
                .hash(h);
        }
    }
}

pub(crate) fn hash_border(
    border: &Option<Border>,
    resolver: &dyn ColorResolver,
    cache: &ImageCache,
    h: &mut DefaultHasher,
) {
    if let Some(b) = border {
        (true, b.width.to_bits()).hash(h);
        hash_paint(&b.paint, resolver, cache, h);
        if let Some(d) = &b.dash {
            d.phase.to_bits().hash(h);
            for v in &d.intervals {
                v.to_bits().hash(h);
            }
        }
    } else {
        false.hash(h);
    }
}

fn hash_stroke(
    stroke: &Option<StrokeStyle>,
    resolver: &dyn ColorResolver,
    cache: &ImageCache,
    h: &mut DefaultHasher,
) {
    if let Some(s) = stroke {
        (true, s.width.to_bits(), s.cap, s.join).hash(h);
        hash_paint(&s.paint, resolver, cache, h);
        if let Some(d) = &s.dash {
            d.phase.to_bits().hash(h);
            for v in &d.intervals {
                v.to_bits().hash(h);
            }
        }
    } else {
        false.hash(h);
    }
}
