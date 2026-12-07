use cosmic_text::{SwashContent, SwashImage};
use tiny_skia::{Mask, Pixmap};

use crate::color::Color;

pub(crate) fn blit_glyph(
    target: &mut Pixmap,
    img: &SwashImage,
    gx: i32,
    gy: i32,
    color: Color,
    clip_rect: (i32, i32, i32, i32),
    clip_mask: Option<&Mask>,
) {
    let tw = target.width() as i32;
    let th = target.height() as i32;
    let gw = img.placement.width as i32;
    let gh = img.placement.height as i32;
    let min_x = clip_rect.0.max(0);
    let min_y = clip_rect.1.max(0);
    let max_x = clip_rect.2.min(tw);
    let max_y = clip_rect.3.min(th);
    let dst = target.data_mut();
    let mask_data = clip_mask.map(|m| m.data());

    for row in 0..gh {
        let dy = gy + row;
        if dy < min_y || dy >= max_y {
            continue;
        }
        for col in 0..gw {
            let dx = gx + col;
            if dx < min_x || dx >= max_x {
                continue;
            }
            let pidx = (dy * tw + dx) as usize;
            let clip_a = mask_data.map_or(255u32, |m| u32::from(m[pidx]));
            if clip_a == 0 {
                continue;
            }
            let (sr, sg, sb, sa) = sample_glyph(img, row, col, gw, color, clip_a);
            if sa == 0 {
                continue;
            }
            let di = pidx * 4;
            let inv = 255 - sa;
            dst[di] = (sr + (u32::from(dst[di]) * inv + 127) / 255).min(255) as u8;
            dst[di + 1] = (sg + (u32::from(dst[di + 1]) * inv + 127) / 255).min(255) as u8;
            dst[di + 2] = (sb + (u32::from(dst[di + 2]) * inv + 127) / 255).min(255) as u8;
            dst[di + 3] = (sa + (u32::from(dst[di + 3]) * inv + 127) / 255).min(255) as u8;
        }
    }
}

fn sample_glyph(
    img: &SwashImage,
    row: i32,
    col: i32,
    gw: i32,
    color: Color,
    clip_a: u32,
) -> (u32, u32, u32, u32) {
    match img.content {
        SwashContent::Mask => {
            let cov = u32::from(img.data[(row * gw + col) as usize]);
            let a = (cov * u32::from(color.a) * clip_a + 32512) / 65025;
            (
                (u32::from(color.r) * a + 127) / 255,
                (u32::from(color.g) * a + 127) / 255,
                (u32::from(color.b) * a + 127) / 255,
                a,
            )
        }
        SwashContent::Color => {
            let i = ((row * gw + col) * 4) as usize;
            let a = (u32::from(img.data[i + 3]) * u32::from(color.a) * clip_a + 32512) / 65025;
            (
                (u32::from(img.data[i]) * a + 127) / 255,
                (u32::from(img.data[i + 1]) * a + 127) / 255,
                (u32::from(img.data[i + 2]) * a + 127) / 255,
                a,
            )
        }
        SwashContent::SubpixelMask => {
            let i = ((row * gw + col) * 3) as usize;
            let cov =
                (u32::from(img.data[i]) + u32::from(img.data[i + 1]) + u32::from(img.data[i + 2]))
                    / 3;
            let a = (cov * u32::from(color.a) * clip_a + 32512) / 65025;
            (
                (u32::from(color.r) * a + 127) / 255,
                (u32::from(color.g) * a + 127) / 255,
                (u32::from(color.b) * a + 127) / 255,
                a,
            )
        }
    }
}
