use tiny_skia::{Mask, Pixmap};

use crate::geom::Rect;
use crate::scene::{Layer, LayerKind};

pub(crate) fn blit_premul(
    target: &mut Pixmap,
    src: &Pixmap,
    dx: i32,
    dy: i32,
    opacity: f32,
    clip_mask: Option<&Mask>,
) {
    let op = (opacity.clamp(0.0, 1.0) * 255.0).round() as u32;
    if op == 0 {
        return;
    }
    let tw = target.width() as i32;
    let th = target.height() as i32;
    let sw = src.width() as i32;
    let sh = src.height() as i32;
    let x0 = dx.max(0);
    let y0 = dy.max(0);
    let x1 = (dx + sw).min(tw);
    let y1 = (dy + sh).min(th);
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    let sx0 = (x0 - dx) as usize;
    let sy0 = (y0 - dy) as usize;
    let cols = (x1 - x0) as usize;
    let rows = (y1 - y0) as usize;
    let t_stride = tw as usize;
    let s_stride = sw as usize;
    let dst_data = target.data_mut();
    let src_data = src.data();

    match (op == 255, clip_mask) {
        (true, None) => {
            for r in 0..rows {
                let d_row = ((y0 as usize + r) * t_stride + x0 as usize) * 4;
                let s_row = ((sy0 + r) * s_stride + sx0) * 4;
                blend_row_opaque_no_mask(
                    &mut dst_data[d_row..d_row + cols * 4],
                    &src_data[s_row..s_row + cols * 4],
                );
            }
        }
        (false, None) => {
            for r in 0..rows {
                let d_row = ((y0 as usize + r) * t_stride + x0 as usize) * 4;
                let s_row = ((sy0 + r) * s_stride + sx0) * 4;
                blend_row_opacity_no_mask(
                    &mut dst_data[d_row..d_row + cols * 4],
                    &src_data[s_row..s_row + cols * 4],
                    op,
                );
            }
        }
        (_, Some(mask)) => {
            let m_data = mask.data();
            for r in 0..rows {
                let dy_idx = y0 as usize + r;
                let d_row = (dy_idx * t_stride + x0 as usize) * 4;
                let m_row = dy_idx * t_stride + x0 as usize;
                let s_row = ((sy0 + r) * s_stride + sx0) * 4;
                blend_row_masked(
                    &mut dst_data[d_row..d_row + cols * 4],
                    &src_data[s_row..s_row + cols * 4],
                    &m_data[m_row..m_row + cols],
                    op,
                );
            }
        }
    }
}

#[inline]
fn div255(v: u32) -> u32 {
    (v + 128 + ((v + 128) >> 8)) >> 8
}

fn blend_row_opaque_no_mask(dst: &mut [u8], src: &[u8]) {
    let d_px = dst.as_chunks_mut::<4>().0;
    let s_px = src.as_chunks::<4>().0;
    for (d, s) in d_px.iter_mut().zip(s_px.iter()) {
        let sp = u32::from_le_bytes(*s);
        let sa = sp >> 24;
        if sa == 0 {
            continue;
        }
        if sa == 255 {
            *d = *s;
            continue;
        }
        let inv = 255 - sa;
        let dp = u32::from_le_bytes(*d);
        let rb = (dp & 0x00FF_00FF) * inv + 0x0080_0080;
        let rb = ((rb + ((rb >> 8) & 0x00FF_00FF)) >> 8) & 0x00FF_00FF;
        let ga = ((dp >> 8) & 0x00FF_00FF) * inv + 0x0080_0080;
        let ga = ((ga + ((ga >> 8) & 0x00FF_00FF)) >> 8) & 0x00FF_00FF;
        *d = sp.wrapping_add(rb | (ga << 8)).to_le_bytes();
    }
}

fn blend_row_opacity_no_mask(dst: &mut [u8], src: &[u8], op: u32) {
    let d_px = dst.as_chunks_mut::<4>().0;
    let s_px = src.as_chunks::<4>().0;
    for (d, s) in d_px.iter_mut().zip(s_px.iter()) {
        let sa0 = u32::from(s[3]);
        if sa0 == 0 {
            continue;
        }
        let sr = div255(u32::from(s[0]) * op);
        let sg = div255(u32::from(s[1]) * op);
        let sb = div255(u32::from(s[2]) * op);
        let sa = div255(sa0 * op);
        let inv = 255 - sa;
        d[0] = (sr + div255(u32::from(d[0]) * inv)).min(255) as u8;
        d[1] = (sg + div255(u32::from(d[1]) * inv)).min(255) as u8;
        d[2] = (sb + div255(u32::from(d[2]) * inv)).min(255) as u8;
        d[3] = (sa + div255(u32::from(d[3]) * inv)).min(255) as u8;
    }
}

fn blend_row_masked(dst: &mut [u8], src: &[u8], mask: &[u8], op: u32) {
    let d_px = dst.as_chunks_mut::<4>().0;
    let s_px = src.as_chunks::<4>().0;
    for ((d, s), &m) in d_px.iter_mut().zip(s_px.iter()).zip(mask.iter()) {
        let sa0 = u32::from(s[3]);
        if sa0 == 0 || m == 0 {
            continue;
        }
        let cov = if op == 255 {
            u32::from(m)
        } else {
            div255(u32::from(m) * op)
        };
        if cov == 0 {
            continue;
        }
        let sr = div255(u32::from(s[0]) * cov);
        let sg = div255(u32::from(s[1]) * cov);
        let sb = div255(u32::from(s[2]) * cov);
        let sa = div255(sa0 * cov);
        let inv = 255 - sa;
        d[0] = (sr + div255(u32::from(d[0]) * inv)).min(255) as u8;
        d[1] = (sg + div255(u32::from(d[1]) * inv)).min(255) as u8;
        d[2] = (sb + div255(u32::from(d[2]) * inv)).min(255) as u8;
        d[3] = (sa + div255(u32::from(d[3]) * inv)).min(255) as u8;
    }
}

pub(crate) fn copy_patch_into(target: &mut Pixmap, patch: &Pixmap, x0: usize, y0: usize) {
    let tw = target.width() as usize;
    let pw = patch.width() as usize;
    let ph = patch.height() as usize;
    let src = patch.data();
    let dst = target.data_mut();
    for row in 0..ph {
        let s_off = row * pw * 4;
        let d_off = ((y0 + row) * tw + x0) * 4;
        let len = pw * 4;
        dst[d_off..d_off + len].copy_from_slice(&src[s_off..s_off + len]);
    }
}

pub(crate) fn expand_for_backdrop_blur(layers: &[Layer], mut damage: Rect) -> Rect {
    for layer in layers {
        if layer.style.backdrop_blur >= 0.25 {
            let pad = layer.style.backdrop_blur * 3.0;
            let b = layer.local_bounds().inflate(pad, pad);
            if b.intersect(damage).is_some() {
                damage = damage.union(b);
            }
        }
        if let LayerKind::Group { children, .. } = &layer.kind {
            damage = expand_for_backdrop_blur(children, damage);
        }
    }
    damage
}

pub(crate) fn pixel_rect(logical: Rect, scale: f32, max_w: u32, max_h: u32) -> Rect {
    let x0 = (logical.x * scale).floor().clamp(0.0, max_w as f32);
    let y0 = (logical.y * scale).floor().clamp(0.0, max_h as f32);
    let x1 = (logical.right() * scale).ceil().clamp(x0, max_w as f32);
    let y1 = (logical.bottom() * scale).ceil().clamp(y0, max_h as f32);
    Rect::from_ltrb(x0, y0, x1, y1)
}
