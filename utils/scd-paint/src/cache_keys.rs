use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use tiny_skia::Transform;

use crate::assets::ImageCache;
use crate::color::{Color, ColorResolver, ImageFit};
use crate::damage_hash::{hash_border, hash_glow, hash_paint, hash_rect, hash_transform};
use crate::effects::ShadowSpec;
use crate::path::{ClipShape, PathCommand, PathData};
use crate::scene::{Layer, LayerId, LayerKind};
use crate::style::StateOverride;

pub(crate) fn hash_path_data(path: &PathData, h: &mut DefaultHasher) {
    path.commands.len().hash(h);
    for cmd in &path.commands {
        match *cmd {
            PathCommand::MoveTo(p) => (0u8, p.x.to_bits(), p.y.to_bits()).hash(h),
            PathCommand::LineTo(p) => (1u8, p.x.to_bits(), p.y.to_bits()).hash(h),
            PathCommand::QuadTo(c, p) => (
                2u8,
                c.x.to_bits(),
                c.y.to_bits(),
                p.x.to_bits(),
                p.y.to_bits(),
            )
                .hash(h),
            PathCommand::CubicTo(c1, c2, p) => (
                3u8,
                c1.x.to_bits(),
                c1.y.to_bits(),
                c2.x.to_bits(),
                c2.y.to_bits(),
                p.x.to_bits(),
                p.y.to_bits(),
            )
                .hash(h),
            PathCommand::Close => 4u8.hash(h),
        }
    }
}

pub(crate) fn hash_clip_shape(clip: &ClipShape, h: &mut DefaultHasher) {
    match clip {
        ClipShape::Rect(r) => {
            0u8.hash(h);
            hash_rect(*r, h);
        }
        ClipShape::RoundedRect { rect, radii } => {
            1u8.hash(h);
            hash_rect(*rect, h);
            (
                radii.top_left.to_bits(),
                radii.top_right.to_bits(),
                radii.bottom_right.to_bits(),
                radii.bottom_left.to_bits(),
            )
                .hash(h);
        }
        ClipShape::Path(p) => {
            2u8.hash(h);
            hash_path_data(p, h);
        }
    }
}

pub(crate) fn hash_state_override(
    ov: &StateOverride,
    resolver: &dyn ColorResolver,
    cache: &ImageCache,
    h: &mut DefaultHasher,
) {
    ov.opacity.map(f32::to_bits).hash(h);
    ov.scale.map(f32::to_bits).hash(h);
    ov.translate_x.map(f32::to_bits).hash(h);
    ov.translate_y.map(f32::to_bits).hash(h);
    if let Some(fill) = &ov.fill {
        true.hash(h);
        hash_paint(fill, resolver, cache, h);
    } else {
        false.hash(h);
    }
    hash_border(&ov.border, resolver, cache, h);
    if let Some(glow) = &ov.glow {
        true.hash(h);
        hash_glow(glow, resolver, h);
    } else {
        false.hash(h);
    }
    ov.text_color.as_ref().map(|c| c.resolve(resolver)).hash(h);
    ov.svg_tint.as_ref().map(|c| c.resolve(resolver)).hash(h);
}

pub(crate) fn hash_shape_geometry(layer: &Layer) -> u64 {
    let mut h = DefaultHasher::new();
    match &layer.kind {
        LayerKind::Rect { rect, .. } => {
            0u8.hash(&mut h);
            hash_rect(*rect, &mut h);
        }
        LayerKind::RoundedRect { rect, radii, .. } | LayerKind::Image { rect, radii, .. } => {
            1u8.hash(&mut h);
            hash_rect(*rect, &mut h);
            (
                radii.top_left.to_bits(),
                radii.top_right.to_bits(),
                radii.bottom_right.to_bits(),
                radii.bottom_left.to_bits(),
            )
                .hash(&mut h);
        }
        LayerKind::Ellipse { rect, .. } => {
            2u8.hash(&mut h);
            hash_rect(*rect, &mut h);
        }
        LayerKind::Path { path, .. } => {
            3u8.hash(&mut h);
            hash_path_data(path, &mut h);
        }
        LayerKind::Svg { rect, .. } | LayerKind::Text(crate::text::TextLayer { rect, .. }) => {
            4u8.hash(&mut h);
            hash_rect(*rect, &mut h);
        }
        LayerKind::Group { .. } => {
            5u8.hash(&mut h);
            hash_rect(layer.local_bounds(), &mut h);
        }
    }
    h.finish()
}

fn split_tf_translation(tf: Transform) -> (i32, i32, u32, u32) {
    let bx = tf.tx.floor() as i32;
    let by = tf.ty.floor() as i32;
    let fx = ((tf.tx - bx as f32) * 16.0).round() as u32;
    let fy = ((tf.ty - by as f32) * 16.0).round() as u32;
    (bx, by, fx, fy)
}

pub(crate) fn shadow_cache_key(
    shape_hash: u64,
    world_tf: Transform,
    spec: &ShadowSpec,
    rel_box: (i32, i32, u32, u32),
) -> (u64, i32, i32) {
    let (bx, by, fx, fy) = split_tf_translation(world_tf);
    let mut h = DefaultHasher::new();
    (
        shape_hash,
        world_tf.sx.to_bits(),
        world_tf.kx.to_bits(),
        world_tf.ky.to_bits(),
        world_tf.sy.to_bits(),
        fx,
        fy,
        rel_box,
    )
        .hash(&mut h);
    (
        spec.offset_x.to_bits(),
        spec.offset_y.to_bits(),
        spec.blur.to_bits(),
        spec.spread.to_bits(),
        spec.color,
    )
        .hash(&mut h);
    (h.finish(), bx, by)
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn pixmap_shadow_cache_key(
    svg_key: &str,
    svg_rev: u64,
    w: u32,
    h_px: u32,
    fit: ImageFit,
    tint: Option<Color>,
    draw_tf: Transform,
    scale: f32,
    spec: &ShadowSpec,
) -> (u64, i32, i32) {
    let (bx, by, fx, fy) = split_tf_translation(draw_tf);
    let mut h = DefaultHasher::new();
    (svg_key, svg_rev, w, h_px, fit, tint).hash(&mut h);
    (
        draw_tf.sx.to_bits(),
        draw_tf.kx.to_bits(),
        draw_tf.ky.to_bits(),
        draw_tf.sy.to_bits(),
        fx,
        fy,
        scale.to_bits(),
    )
        .hash(&mut h);
    (
        spec.offset_x.to_bits(),
        spec.offset_y.to_bits(),
        spec.blur.to_bits(),
        spec.spread.to_bits(),
        spec.color,
    )
        .hash(&mut h);
    (h.finish(), bx, by)
}

pub(crate) fn layer_blur_cache_key(
    body_hash: u64,
    world_tf: Transform,
    sigma_logical: f32,
    scale: f32,
) -> (u64, i32, i32) {
    let (bx, by, fx, fy) = split_tf_translation(world_tf);
    let mut h = DefaultHasher::new();
    (
        body_hash,
        world_tf.sx.to_bits(),
        world_tf.kx.to_bits(),
        world_tf.ky.to_bits(),
        world_tf.sy.to_bits(),
        fx,
        fy,
        sigma_logical.to_bits(),
        scale.to_bits(),
    )
        .hash(&mut h);
    (h.finish(), bx, by)
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn backdrop_blur_cache_key(
    shape_hash: u64,
    world_tf: Transform,
    sigma_logical: f32,
    x0: i32,
    y0: i32,
    rw: u32,
    rh: u32,
    under_hash: u64,
) -> u64 {
    let mut h = DefaultHasher::new();
    shape_hash.hash(&mut h);
    hash_transform(world_tf, &mut h);
    (sigma_logical.to_bits(), x0, y0, rw, rh, under_hash).hash(&mut h);
    h.finish()
}

pub(crate) fn subtree_cache_key(
    id: &LayerId,
    subtree_hash: u64,
    world_tf: Transform,
    scale: f32,
) -> (u64, i32, i32) {
    let (bx, by, fx, fy) = split_tf_translation(world_tf);
    let mut h = DefaultHasher::new();
    (
        id,
        subtree_hash,
        world_tf.sx.to_bits(),
        world_tf.kx.to_bits(),
        world_tf.ky.to_bits(),
        world_tf.sy.to_bits(),
        fx,
        fy,
        scale.to_bits(),
    )
        .hash(&mut h);
    (h.finish(), bx, by)
}
