use std::time::Duration;

use tiny_skia::{Mask, Pixmap, Transform};

use crate::assets::ImageCache;
use crate::cache_keys::hash_shape_geometry;
use crate::color::ColorResolver;
use crate::damage::{LayerEvalEntry, compute_under_hash};
use crate::effect_cache::EffectCache;
use crate::effects::paint_shadows_and_glows;
use crate::effects_pixmap::apply_backdrop_blur;
use crate::geom::Rect;
use crate::paint_body::paint_body;
use crate::paint_cache::{paint_blurred_layer, paint_opacity_layer, try_paint_cached_subtree};
use crate::paint_ops::{intersect_mask, is_cacheable_static_layer, layer_shape_path};
use crate::resolve::resolve_style;
use crate::scene::{InteractionState, Layer, LayerKind};
use crate::text_render::FontRegistry;

pub(crate) struct PaintCtx<'a> {
    pub resolver: &'a dyn ColorResolver,
    pub cache: &'a mut ImageCache,
    pub fonts: &'a mut FontRegistry,
    pub effects: &'a mut EffectCache,
    pub entries: &'a [LayerEvalEntry],
    pub cursor: usize,
    pub scene_hash: u64,
    pub canvas_size: (u32, u32),
    pub patch_offset: (i32, i32),
    pub now: Duration,
    pub state: &'a InteractionState,
    pub scale: f32,
    pub cull_rect: Option<Rect>,
}

pub(crate) fn paint_layer(
    target: &mut Pixmap,
    layer: &Layer,
    parent_tf: Transform,
    outer_clip: Option<&Mask>,
    ctx: &mut PaintCtx<'_>,
) {
    let my_idx = ctx.cursor;
    let subtree_count = ctx.entries[my_idx].subtree_count;
    let next_cursor = my_idx + subtree_count;
    ctx.cursor = my_idx + 1;
    paint_layer_inner(
        target,
        layer,
        my_idx,
        next_cursor,
        parent_tf,
        outer_clip,
        ctx,
    );
    ctx.cursor = next_cursor;
}

#[allow(clippy::too_many_arguments)]
fn paint_layer_inner(
    target: &mut Pixmap,
    layer: &Layer,
    my_idx: usize,
    next_cursor: usize,
    parent_tf: Transform,
    outer_clip: Option<&Mask>,
    ctx: &mut PaintCtx<'_>,
) {
    if !layer.style.visible {
        return;
    }
    let resolved = resolve_style(layer, ctx.now, ctx.state);
    if resolved.opacity <= 0.001 {
        return;
    }

    let bounds = layer.local_bounds();
    let local_tf = layer
        .effective_transform(ctx.now, ctx.state)
        .to_skia(bounds.center());
    let world_tf = parent_tf.pre_concat(local_tf);

    if let Some(cull) = ctx.cull_rect {
        let pad = crate::damage_hash::effect_padding(layer) * ctx.scale + 4.0;
        let wb = bounds.transform_bounds(world_tf).inflate(pad, pad);
        if wb.intersect(cull).is_none() {
            return;
        }
    }

    let shape = layer_shape_path(layer);
    let shape_hash = hash_shape_geometry(layer);

    if resolved.backdrop_blur >= 0.25
        && let Some(path) = shape.as_ref()
    {
        let pad = resolved.backdrop_blur * 3.0 + 1.0;
        let logical_rect = ctx.entries[my_idx].bounds.inflate(pad, pad);
        let under_hash = compute_under_hash(ctx.entries, my_idx, logical_rect, ctx.scene_hash);
        apply_backdrop_blur(
            target,
            path,
            shape_hash,
            bounds,
            world_tf,
            resolved.backdrop_blur,
            under_hash,
            ctx.canvas_size,
            ctx.patch_offset,
            outer_clip,
            ctx.effects,
        );
    }

    let is_svg = matches!(layer.kind, LayerKind::Svg { .. });
    if !is_svg
        && (!layer.style.shadows.is_empty() || !resolved.glows.is_empty())
        && let Some(path) = shape.as_ref()
    {
        paint_shadows_and_glows(
            target,
            path,
            shape_hash,
            bounds,
            world_tf,
            &layer.style.shadows,
            &resolved.glows,
            ctx.resolver,
            ctx.canvas_size,
            ctx.patch_offset,
            outer_clip,
            ctx.effects,
        );
    }

    if resolved.blur >= 0.25 {
        paint_blurred_layer(
            target,
            layer,
            &resolved,
            ctx.entries[my_idx].body_hash,
            bounds,
            world_tf,
            outer_clip,
            ctx,
        );
        return;
    }

    let entry_sub_hash = ctx.entries[my_idx].subtree_hash;
    let entry_has_anim = ctx.entries[my_idx].has_animations;
    let entry_has_bd = ctx.entries[my_idx].has_backdrop_blur;
    if resolved.opacity >= 0.999
        && !entry_has_anim
        && !entry_has_bd
        && is_cacheable_static_layer(layer)
        && try_paint_cached_subtree(
            target,
            layer,
            &resolved,
            my_idx,
            next_cursor,
            entry_sub_hash,
            world_tf,
            outer_clip,
            ctx,
        )
    {
        return;
    }

    if resolved.opacity < 0.999 {
        paint_opacity_layer(target, layer, &resolved, bounds, world_tf, outer_clip, ctx);
        return;
    }

    let target_tf = shift_to_target(world_tf, ctx.patch_offset);
    let combined = build_combined_clip(target, layer, target_tf, outer_clip);
    paint_body(
        target,
        layer,
        &resolved,
        world_tf,
        target_tf,
        combined.as_ref().or(outer_clip),
        ctx,
    );
}

pub(crate) fn shift_to_target(tf: Transform, offset: (i32, i32)) -> Transform {
    if offset == (0, 0) {
        tf
    } else {
        tf.post_translate(-(offset.0 as f32), -(offset.1 as f32))
    }
}

pub(crate) fn build_combined_clip(
    target: &Pixmap,
    layer: &Layer,
    target_tf: Transform,
    outer_clip: Option<&Mask>,
) -> Option<Mask> {
    let path = layer.style.clip.as_ref()?.to_skia_path()?;
    intersect_mask(target, &path, target_tf, outer_clip)
}
