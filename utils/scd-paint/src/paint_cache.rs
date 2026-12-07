use std::sync::Arc;

use tiny_skia::{Mask, Pixmap, PixmapPaint, Transform};

use crate::blur::gaussian_blur_rgba;
use crate::cache_keys::{layer_blur_cache_key, subtree_cache_key};
use crate::effect_cache::{CachedTile, pixmap_bytes};
use crate::effects::blit_tile_if_visible;
use crate::geom::Rect;
use crate::paint::{PaintCtx, build_combined_clip, shift_to_target};
use crate::paint_body::paint_body;
use crate::resolve::ResolvedStyle;
use crate::scene::Layer;

#[allow(clippy::too_many_arguments)]
pub(crate) fn paint_blurred_layer(
    target: &mut Pixmap,
    layer: &Layer,
    resolved: &ResolvedStyle,
    body_hash: u64,
    bounds: Rect,
    world_tf: Transform,
    outer_clip: Option<&Mask>,
    ctx: &mut PaintCtx<'_>,
) {
    let (key, bx, by) = layer_blur_cache_key(body_hash, world_tf, resolved.blur, ctx.scale);
    let paint = PixmapPaint {
        opacity: resolved.opacity.clamp(0.0, 1.0),
        ..PixmapPaint::default()
    };
    if let Some(hit) = ctx.effects.layer_blurs.get(&key) {
        let tile = hit.clone();
        blit_with_paint(
            target,
            &tile.pixmap,
            bx + tile.ox - ctx.patch_offset.0,
            by + tile.oy - ctx.patch_offset.1,
            &paint,
            outer_clip,
        );
        return;
    }
    let sigma = resolved.blur * ctx.scale;
    let pad = (sigma * 3.0).ceil() as i32 + 2;
    let wb = bounds.transform_bounds(world_tf);
    let x0 = (wb.x.floor() as i32 - pad).max(0);
    let y0 = (wb.y.floor() as i32 - pad).max(0);
    let x1 = (wb.right().ceil() as i32 + pad).min(ctx.canvas_size.0 as i32);
    let y1 = (wb.bottom().ceil() as i32 + pad).min(ctx.canvas_size.1 as i32);
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    let Some(mut scratch) = Pixmap::new((x1 - x0) as u32, (y1 - y0) as u32) else {
        return;
    };
    let saved_offset = ctx.patch_offset;
    let saved_cull = ctx.cull_rect;
    ctx.patch_offset = (x0, y0);
    ctx.cull_rect = None;
    let local_tf = shift_to_target(world_tf, (x0, y0));
    let local_clip = build_combined_clip(&scratch, layer, local_tf, None);
    paint_body(
        &mut scratch,
        layer,
        resolved,
        world_tf,
        local_tf,
        local_clip.as_ref(),
        ctx,
    );
    ctx.patch_offset = saved_offset;
    ctx.cull_rect = saved_cull;
    let (w, h) = (scratch.width() as usize, scratch.height() as usize);
    gaussian_blur_rgba(scratch.data_mut(), w, h, sigma);
    let bytes = pixmap_bytes(&scratch);
    let pm = Arc::new(scratch);
    ctx.effects.layer_blurs.insert(
        key,
        CachedTile {
            pixmap: Arc::clone(&pm),
            ox: x0 - bx,
            oy: y0 - by,
        },
        bytes,
    );
    blit_with_paint(
        target,
        &pm,
        x0 - ctx.patch_offset.0,
        y0 - ctx.patch_offset.1,
        &paint,
        outer_clip,
    );
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn try_paint_cached_subtree(
    target: &mut Pixmap,
    layer: &Layer,
    resolved: &ResolvedStyle,
    my_idx: usize,
    next_cursor: usize,
    subtree_hash: u64,
    world_tf: Transform,
    outer_clip: Option<&Mask>,
    ctx: &mut PaintCtx<'_>,
) -> bool {
    let (key, bx, by) = subtree_cache_key(&layer.id, subtree_hash, world_tf, ctx.scale);
    if let Some(hit) = ctx.effects.subtrees.get(&key) {
        let tile = hit.clone();
        blit_tile_if_visible(
            target,
            &tile.pixmap,
            bx + tile.ox - ctx.patch_offset.0,
            by + tile.oy - ctx.patch_offset.1,
            outer_clip,
        );
        return true;
    }
    if !ctx.effects.record_group_stability(&layer.id, subtree_hash) {
        return false;
    }
    let logical = if matches!(layer.kind, crate::scene::LayerKind::Group { .. }) {
        let mut r = Rect::default();
        for entry in &ctx.entries[my_idx..next_cursor] {
            r = r.union(entry.bounds);
        }
        r
    } else {
        layer.local_bounds().inflate(6.0, 6.0)
    };
    let x0 = (logical.x * ctx.scale).floor().max(0.0) as i32;
    let y0 = (logical.y * ctx.scale).floor().max(0.0) as i32;
    let x1 = (logical.right() * ctx.scale)
        .ceil()
        .min(ctx.canvas_size.0 as f32) as i32;
    let y1 = (logical.bottom() * ctx.scale)
        .ceil()
        .min(ctx.canvas_size.1 as f32) as i32;
    if x1 <= x0 || y1 <= y0 || (x1 - x0) > 2048 || (y1 - y0) > 2048 {
        return false;
    }
    let Some(mut scratch) = Pixmap::new((x1 - x0) as u32, (y1 - y0) as u32) else {
        return false;
    };
    let saved_offset = ctx.patch_offset;
    let saved_cull = ctx.cull_rect;
    ctx.patch_offset = (x0, y0);
    ctx.cull_rect = None;
    let local_tf = shift_to_target(world_tf, (x0, y0));
    let local_clip = build_combined_clip(&scratch, layer, local_tf, None);
    paint_body(
        &mut scratch,
        layer,
        resolved,
        world_tf,
        local_tf,
        local_clip.as_ref(),
        ctx,
    );
    ctx.patch_offset = saved_offset;
    ctx.cull_rect = saved_cull;
    let bytes = pixmap_bytes(&scratch);
    let pm = Arc::new(scratch);
    ctx.effects.subtrees.insert(
        key,
        CachedTile {
            pixmap: Arc::clone(&pm),
            ox: x0 - bx,
            oy: y0 - by,
        },
        bytes,
    );
    blit_tile_if_visible(
        target,
        &pm,
        x0 - ctx.patch_offset.0,
        y0 - ctx.patch_offset.1,
        outer_clip,
    );
    true
}

pub(crate) fn paint_opacity_layer(
    target: &mut Pixmap,
    layer: &Layer,
    resolved: &ResolvedStyle,
    bounds: Rect,
    world_tf: Transform,
    outer_clip: Option<&Mask>,
    ctx: &mut PaintCtx<'_>,
) {
    let wb = bounds.transform_bounds(world_tf);
    let mut x0 = (wb.x.floor() as i32 - 2).max(0);
    let mut y0 = (wb.y.floor() as i32 - 2).max(0);
    let mut x1 = (wb.right().ceil() as i32 + 2).min(ctx.canvas_size.0 as i32);
    let mut y1 = (wb.bottom().ceil() as i32 + 2).min(ctx.canvas_size.1 as i32);
    if let Some(cull) = ctx.cull_rect {
        x0 = x0.max(cull.x.floor() as i32 - 2);
        y0 = y0.max(cull.y.floor() as i32 - 2);
        x1 = x1.min(cull.right().ceil() as i32 + 2);
        y1 = y1.min(cull.bottom().ceil() as i32 + 2);
    }
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    let Some(mut scratch) = Pixmap::new((x1 - x0) as u32, (y1 - y0) as u32) else {
        return;
    };
    let saved_offset = ctx.patch_offset;
    ctx.patch_offset = (x0, y0);
    let local_tf = shift_to_target(world_tf, (x0, y0));
    let local_clip = build_combined_clip(&scratch, layer, local_tf, None);
    paint_body(
        &mut scratch,
        layer,
        resolved,
        world_tf,
        local_tf,
        local_clip.as_ref(),
        ctx,
    );
    ctx.patch_offset = saved_offset;
    let paint = PixmapPaint {
        opacity: resolved.opacity.clamp(0.0, 1.0),
        ..PixmapPaint::default()
    };
    blit_with_paint(
        target,
        &scratch,
        x0 - ctx.patch_offset.0,
        y0 - ctx.patch_offset.1,
        &paint,
        outer_clip,
    );
}

fn blit_with_paint(
    target: &mut Pixmap,
    pm: &Pixmap,
    dx: i32,
    dy: i32,
    paint: &PixmapPaint,
    clip_mask: Option<&Mask>,
) {
    crate::blit::blit_premul(target, pm, dx, dy, paint.opacity, clip_mask);
}
