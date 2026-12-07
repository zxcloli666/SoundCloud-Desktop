use image::RgbaImage;
use image::imageops::FilterType;
use tiny_skia::{IntSize, Pixmap, Transform};

use crate::color::{Color, ImageFit};

pub(crate) fn render_fitted_image(
    src: &RgbaImage,
    dst_w: u32,
    dst_h: u32,
    fit: ImageFit,
) -> Option<Pixmap> {
    let (sw, sh) = (src.width(), src.height());
    if sw == 0 || sh == 0 {
        return None;
    }
    let mut out = Pixmap::new(dst_w, dst_h)?;
    let (scaled_w, scaled_h, ox, oy) = match fit {
        ImageFit::Fill => (dst_w, dst_h, 0i32, 0i32),
        ImageFit::Contain => {
            let k = (dst_w as f32 / sw as f32).min(dst_h as f32 / sh as f32);
            let rw = ((sw as f32 * k).round() as u32).max(1);
            let rh = ((sh as f32 * k).round() as u32).max(1);
            (
                rw,
                rh,
                ((dst_w as i32) - (rw as i32)) / 2,
                ((dst_h as i32) - (rh as i32)) / 2,
            )
        }
        ImageFit::Cover => {
            let k = (dst_w as f32 / sw as f32).max(dst_h as f32 / sh as f32);
            let rw = ((sw as f32 * k).round() as u32).max(1);
            let rh = ((sh as f32 * k).round() as u32).max(1);
            (
                rw,
                rh,
                ((dst_w as i32) - (rw as i32)) / 2,
                ((dst_h as i32) - (rh as i32)) / 2,
            )
        }
    };
    let resized = if scaled_w == sw && scaled_h == sh {
        src.clone()
    } else {
        let filter = if scaled_w < sw || scaled_h < sh {
            FilterType::Lanczos3
        } else {
            FilterType::CatmullRom
        };
        image::imageops::resize(src, scaled_w, scaled_h, filter)
    };
    let dst_data = out.data_mut();
    let src_raw = resized.as_raw();
    for y in 0..scaled_h {
        let dy = y as i32 + oy;
        if dy < 0 || dy >= dst_h as i32 {
            continue;
        }
        for x in 0..scaled_w {
            let dx = x as i32 + ox;
            if dx < 0 || dx >= dst_w as i32 {
                continue;
            }
            let si = ((y * scaled_w + x) * 4) as usize;
            let di = (((dy as u32) * dst_w + (dx as u32)) * 4) as usize;
            let a = u16::from(src_raw[si + 3]);
            dst_data[di] = ((u16::from(src_raw[si]) * a + 127) / 255) as u8;
            dst_data[di + 1] = ((u16::from(src_raw[si + 1]) * a + 127) / 255) as u8;
            dst_data[di + 2] = ((u16::from(src_raw[si + 2]) * a + 127) / 255) as u8;
            dst_data[di + 3] = a as u8;
        }
    }
    let _ = IntSize::from_wh(dst_w, dst_h);
    Some(out)
}

pub(crate) fn fit_transform(sw: f32, sh: f32, dw: f32, dh: f32, fit: ImageFit) -> Transform {
    if sw <= 0.0 || sh <= 0.0 {
        return Transform::identity();
    }
    match fit {
        ImageFit::Fill => Transform::from_scale(dw / sw, dh / sh),
        ImageFit::Contain => {
            let k = (dw / sw).min(dh / sh);
            Transform::from_translate((dw - sw * k) * 0.5, (dh - sh * k) * 0.5).pre_scale(k, k)
        }
        ImageFit::Cover => {
            let k = (dw / sw).max(dh / sh);
            Transform::from_translate((dw - sw * k) * 0.5, (dh - sh * k) * 0.5).pre_scale(k, k)
        }
    }
}

pub(crate) fn apply_tint(pixmap: &mut Pixmap, tint: Color) {
    let (tr, tg, tb, ta) = (
        u16::from(tint.r),
        u16::from(tint.g),
        u16::from(tint.b),
        u16::from(tint.a),
    );
    for px in pixmap.data_mut().as_chunks_mut::<4>().0 {
        let a = (u16::from(px[3]) * ta + 127) / 255;
        px[0] = ((tr * a + 127) / 255) as u8;
        px[1] = ((tg * a + 127) / 255) as u8;
        px[2] = ((tb * a + 127) / 255) as u8;
        px[3] = a as u8;
    }
}
