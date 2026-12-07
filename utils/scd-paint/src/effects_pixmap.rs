use std::sync::Arc;

use tiny_skia::{FillRule, Mask, Path, Pixmap, PixmapPaint, Transform};

use crate::assets::apply_alpha_mask;
use crate::blit::blit_premul;
use crate::blur::{gaussian_blur_alpha, gaussian_blur_rgba};
use crate::cache_keys::{backdrop_blur_cache_key, pixmap_shadow_cache_key};
use crate::color::{Color, ColorResolver, ImageFit};
use crate::effect_cache::{CachedTile, EffectCache, pixmap_bytes};
use crate::effects::{ShadowSpec, blit_tile_if_visible, colorize_mask, transform_scale};
use crate::geom::Rect;
use crate::style::{Glow, Shadow};

#[allow(clippy::too_many_arguments)]
pub(crate) fn apply_backdrop_blur(
    target: &mut Pixmap,
    shape_path: &Path,
    shape_hash: u64,
    local_bounds: Rect,
    world_tf: Transform,
    sigma_logical: f32,
    under_hash: u64,
    canvas_size: (u32, u32),
    patch_offset: (i32, i32),
    clip_mask: Option<&Mask>,
    effects: &mut EffectCache,
) {
    if sigma_logical < 0.25 {
        return;
    }
    let scale = transform_scale(world_tf);
    let sigma = sigma_logical * scale;
    let pad = (sigma * 3.0).ceil() as i32;
    let b = local_bounds.transform_bounds(world_tf);
    let (cw, ch) = (canvas_size.0 as i32, canvas_size.1 as i32);
    let x0 = (b.x.floor() as i32 - pad).max(0);
    let y0 = (b.y.floor() as i32 - pad).max(0);
    let x1 = (b.right().ceil() as i32 + pad).min(cw);
    let y1 = (b.bottom().ceil() as i32 + pad).min(ch);
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    let (rw, rh) = ((x1 - x0) as u32, (y1 - y0) as u32);
    let key = backdrop_blur_cache_key(
        shape_hash,
        world_tf,
        sigma_logical,
        x0,
        y0,
        rw,
        rh,
        under_hash,
    );
    if let Some(hit) = effects.backdrop_blurs.get(&key) {
        let tile = hit.clone();
        blit_premul(
            target,
            &tile.pixmap,
            tile.ox - patch_offset.0,
            tile.oy - patch_offset.1,
            1.0,
            clip_mask,
        );
        return;
    }
    let Some(mut region) = Pixmap::new(rw, rh) else {
        return;
    };
    copy_region_from_target(target, &mut region, x0, y0, x1, patch_offset);
    gaussian_blur_rgba(region.data_mut(), rw as usize, rh as usize, sigma);
    let Some(mut local_mask) = Mask::new(rw, rh) else {
        return;
    };
    let local_tf = world_tf.post_translate(-(x0 as f32), -(y0 as f32));
    local_mask.fill_path(shape_path, FillRule::Winding, true, local_tf);
    apply_alpha_mask(&mut region, local_mask.data());
    let bytes = pixmap_bytes(&region);
    let pm = Arc::new(region);
    effects.backdrop_blurs.insert(
        key,
        CachedTile {
            pixmap: Arc::clone(&pm),
            ox: x0,
            oy: y0,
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

fn copy_region_from_target(
    target: &Pixmap,
    region: &mut Pixmap,
    x0: i32,
    y0: i32,
    x1: i32,
    patch_offset: (i32, i32),
) {
    let src = target.data();
    let (tw, th) = (target.width() as i32, target.height() as i32);
    let (rw, rh) = (region.width() as i32, region.height() as i32);
    let dst = region.data_mut();
    for row in 0..rh {
        let sy = y0 + row - patch_offset.1;
        if sy < 0 || sy >= th {
            continue;
        }
        let sx_start = (x0 - patch_offset.0).max(0);
        let sx_end = (x1 - patch_offset.0).min(tw);
        if sx_end <= sx_start {
            continue;
        }
        let dx_start = sx_start - (x0 - patch_offset.0);
        let s_off = ((sy * tw + sx_start) * 4) as usize;
        let d_off = ((row * rw + dx_start) * 4) as usize;
        let len = ((sx_end - sx_start) * 4) as usize;
        dst[d_off..d_off + len].copy_from_slice(&src[s_off..s_off + len]);
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn paint_pixmap_shadows(
    target: &mut Pixmap,
    src: &Pixmap,
    svg_key: &str,
    svg_rev: u64,
    fit: ImageFit,
    tint: Option<Color>,
    draw_tf: Transform,
    shadows: &[Shadow],
    glows: &[Glow],
    resolver: &dyn ColorResolver,
    scale: f32,
    patch_offset: (i32, i32),
    clip_mask: Option<&Mask>,
    effects: &mut EffectCache,
) {
    let mut specs = Vec::with_capacity(shadows.len() + glows.len());
    for sh in shadows {
        specs.push(ShadowSpec {
            offset_x: sh.offset_x,
            offset_y: sh.offset_y,
            blur: sh.blur,
            spread: sh.spread,
            color: sh.color.resolve(resolver),
        });
    }
    for gl in glows {
        specs.push(ShadowSpec {
            offset_x: 0.0,
            offset_y: 0.0,
            blur: gl.radius,
            spread: gl.spread,
            color: gl.color.resolve(resolver),
        });
    }
    for spec in &specs {
        if spec.color.a == 0 {
            continue;
        }
        let (key, bx, by) = pixmap_shadow_cache_key(
            svg_key,
            svg_rev,
            src.width(),
            src.height(),
            fit,
            tint,
            draw_tf,
            scale,
            spec,
        );
        if let Some(hit) = effects.shadows.get(&key) {
            let tile = hit.clone();
            blit_tile_if_visible(
                target,
                &tile.pixmap,
                bx + tile.ox - patch_offset.0,
                by + tile.oy - patch_offset.1,
                clip_mask,
            );
            continue;
        }

        let shift = Transform::from_translate(spec.offset_x * scale, spec.offset_y * scale);
        let shifted = draw_tf.post_concat(shift);
        let src_rect = Rect::new(0.0, 0.0, src.width() as f32, src.height() as f32);
        let wb = src_rect.transform_bounds(shifted);
        let sigma = (spec.blur * scale * 0.5).max(0.0);
        let pad = (sigma * 3.0).ceil() as i32 + 2;
        let x0 = wb.x.floor() as i32 - pad;
        let y0 = wb.y.floor() as i32 - pad;
        let x1 = wb.right().ceil() as i32 + pad;
        let y1 = wb.bottom().ceil() as i32 + pad;
        if x1 <= x0 || y1 <= y0 || (x1 - x0) > 4096 || (y1 - y0) > 4096 {
            continue;
        }
        let rw = (x1 - x0) as u32;
        let rh = (y1 - y0) as u32;
        let Some(mut tmp) = Pixmap::new(rw, rh) else {
            continue;
        };
        let local_tf = shifted.post_translate(-(x0 as f32), -(y0 as f32));
        tmp.draw_pixmap(0, 0, src.as_ref(), &PixmapPaint::default(), local_tf, None);
        let mut alpha: Vec<u8> = tmp.data().as_chunks::<4>().0.iter().map(|p| p[3]).collect();
        if sigma >= 0.3 {
            gaussian_blur_alpha(&mut alpha, rw as usize, rh as usize, sigma);
        }
        tmp.data_mut().fill(0);
        colorize_mask(&alpha, tmp.data_mut(), spec.color);
        let bytes = pixmap_bytes(&tmp);
        let pm = Arc::new(tmp);
        effects.shadows.insert(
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
            x0 - patch_offset.0,
            y0 - patch_offset.1,
            clip_mask,
        );
    }
}
