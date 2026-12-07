use std::sync::Arc;

use tiny_skia::{FillRule, Mask, Paint as SkiaPaint, Path, Pixmap, Stroke, Transform};

use crate::blit::blit_premul;
use crate::blur::gaussian_blur_alpha;
use crate::cache_keys::shadow_cache_key;
use crate::color::{Color, ColorResolver};
use crate::effect_cache::{CachedTile, EffectCache, pixmap_bytes};
use crate::geom::Rect;
use crate::style::{Glow, Shadow};

pub struct ShadowSpec {
    pub offset_x: f32,
    pub offset_y: f32,
    pub blur: f32,
    pub spread: f32,
    pub color: Color,
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn paint_shadow_spec(
    target: &mut Pixmap,
    shape_path: &Path,
    shape_hash: u64,
    local_bounds: Rect,
    world_tf: Transform,
    spec: &ShadowSpec,
    canvas_size: (u32, u32),
    patch_offset: (i32, i32),
    clip_mask: Option<&Mask>,
    effects: &mut EffectCache,
) {
    if spec.color.a == 0 {
        return;
    }
    let scale = transform_scale(world_tf);
    let sigma = (spec.blur * scale * 0.5).max(0.0);
    let spread = spec.spread * scale;
    let shift = Transform::from_translate(spec.offset_x * scale, spec.offset_y * scale);
    let shifted_tf = world_tf.post_concat(shift);
    let b = local_bounds.transform_bounds(shifted_tf);
    let pad = (sigma * 3.0 + spread.abs()).ceil() as i32 + 2;
    let (cw, ch) = (canvas_size.0 as i32, canvas_size.1 as i32);
    let x0 = (b.x.floor() as i32 - pad).max(0);
    let y0 = (b.y.floor() as i32 - pad).max(0);
    let x1 = (b.right().ceil() as i32 + pad).min(cw);
    let y1 = (b.bottom().ceil() as i32 + pad).min(ch);
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    let (rw, rh) = ((x1 - x0) as u32, (y1 - y0) as u32);
    let (bx_hint, by_hint) = (world_tf.tx.floor() as i32, world_tf.ty.floor() as i32);
    let (key, bx, by) = shadow_cache_key(
        shape_hash,
        world_tf,
        spec,
        (x0 - bx_hint, y0 - by_hint, rw, rh),
    );
    if let Some(hit) = effects.shadows.get(&key) {
        let tile = hit.clone();
        blit_premul(
            target,
            &tile.pixmap,
            bx + tile.ox - patch_offset.0,
            by + tile.oy - patch_offset.1,
            1.0,
            clip_mask,
        );
        return;
    }
    let Some(mut mask) = Mask::new(rw, rh) else {
        return;
    };
    let local_tf = shifted_tf.post_translate(-(x0 as f32), -(y0 as f32));
    mask.fill_path(shape_path, FillRule::Winding, true, local_tf);
    if spread > 0.25
        && let Some(mut expanded) = Pixmap::new(rw, rh)
    {
        let mut p = SkiaPaint {
            anti_alias: true,
            ..SkiaPaint::default()
        };
        p.set_color_rgba8(255, 255, 255, 255);
        let stroke = Stroke {
            width: spread * 2.0,
            line_join: tiny_skia::LineJoin::Round,
            line_cap: tiny_skia::LineCap::Round,
            ..Stroke::default()
        };
        expanded.stroke_path(shape_path, &p, &stroke, local_tf, None);
        let md = mask.data_mut();
        for (i, px) in expanded.data().as_chunks::<4>().0.iter().enumerate() {
            md[i] = md[i].max(px[3]);
        }
    }
    if sigma >= 0.3 {
        gaussian_blur_alpha(mask.data_mut(), rw as usize, rh as usize, sigma);
    }
    let Some(mut shadow_pm) = Pixmap::new(rw, rh) else {
        return;
    };
    colorize_mask(mask.data(), shadow_pm.data_mut(), spec.color);
    let bytes = pixmap_bytes(&shadow_pm);
    let pm = Arc::new(shadow_pm);
    effects.shadows.insert(
        key,
        CachedTile {
            pixmap: Arc::clone(&pm),
            ox: x0 - bx,
            oy: y0 - by,
        },
        bytes,
    );
    blit_premul(
        target,
        &pm,
        x0 - patch_offset.0,
        y0 - patch_offset.1,
        1.0,
        clip_mask,
    );
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn paint_shadows_and_glows(
    target: &mut Pixmap,
    shape_path: &Path,
    shape_hash: u64,
    local_bounds: Rect,
    world_tf: Transform,
    shadows: &[Shadow],
    glows: &[Glow],
    resolver: &dyn ColorResolver,
    canvas_size: (u32, u32),
    patch_offset: (i32, i32),
    clip_mask: Option<&Mask>,
    effects: &mut EffectCache,
) {
    for sh in shadows {
        let spec = ShadowSpec {
            offset_x: sh.offset_x,
            offset_y: sh.offset_y,
            blur: sh.blur,
            spread: sh.spread,
            color: sh.color.resolve(resolver),
        };
        paint_shadow_spec(
            target,
            shape_path,
            shape_hash,
            local_bounds,
            world_tf,
            &spec,
            canvas_size,
            patch_offset,
            clip_mask,
            effects,
        );
    }
    for gl in glows {
        let spec = ShadowSpec {
            offset_x: 0.0,
            offset_y: 0.0,
            blur: gl.radius,
            spread: gl.spread,
            color: gl.color.resolve(resolver),
        };
        paint_shadow_spec(
            target,
            shape_path,
            shape_hash,
            local_bounds,
            world_tf,
            &spec,
            canvas_size,
            patch_offset,
            clip_mask,
            effects,
        );
    }
}

pub(crate) fn blit_tile_if_visible(
    target: &mut Pixmap,
    pm: &Pixmap,
    dx: i32,
    dy: i32,
    clip_mask: Option<&Mask>,
) {
    blit_premul(target, pm, dx, dy, 1.0, clip_mask);
}

pub(crate) fn colorize_mask(mask: &[u8], out: &mut [u8], color: Color) {
    let (cr, cg, cb, ca) = (
        u16::from(color.r),
        u16::from(color.g),
        u16::from(color.b),
        u16::from(color.a),
    );
    for (i, &m) in mask.iter().enumerate() {
        let a = (u16::from(m) * ca + 127) / 255;
        if a == 0 {
            continue;
        }
        let o = i * 4;
        out[o] = ((cr * a + 127) / 255) as u8;
        out[o + 1] = ((cg * a + 127) / 255) as u8;
        out[o + 2] = ((cb * a + 127) / 255) as u8;
        out[o + 3] = a as u8;
    }
}

pub(crate) fn transform_scale(tf: Transform) -> f32 {
    let sx = (tf.sx * tf.sx + tf.ky * tf.ky).sqrt();
    let sy = (tf.kx * tf.kx + tf.sy * tf.sy).sqrt();
    ((sx + sy) * 0.5).max(0.25)
}
