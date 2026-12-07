use scd_paint::Rect;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct PixelRect {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

impl PixelRect {
    pub(crate) fn full(width: u32, height: u32) -> Self {
        Self {
            x: 0,
            y: 0,
            width,
            height,
        }
    }

    pub(crate) fn right(self) -> u32 {
        self.x.saturating_add(self.width)
    }

    pub(crate) fn bottom(self) -> u32 {
        self.y.saturating_add(self.height)
    }

    pub(crate) fn byte_len(self) -> usize {
        (self.width as usize) * (self.height as usize) * 4
    }

    #[cfg_attr(target_os = "windows", allow(dead_code))]
    pub(crate) fn contains(self, other: Self) -> bool {
        other.x >= self.x
            && other.y >= self.y
            && other.right() <= self.right()
            && other.bottom() <= self.bottom()
    }

    #[cfg_attr(target_os = "windows", allow(dead_code))]
    pub(crate) fn union(self, other: Self) -> Self {
        let x0 = self.x.min(other.x);
        let y0 = self.y.min(other.y);
        let x1 = self.right().max(other.right());
        let y1 = self.bottom().max(other.bottom());
        Self {
            x: x0,
            y: y0,
            width: x1.saturating_sub(x0),
            height: y1.saturating_sub(y0),
        }
    }
}

pub(crate) fn logical_damage_to_pixels(
    damage: Option<Rect>,
    width: u32,
    height: u32,
    scale: f64,
) -> PixelRect {
    let Some(dmg) = damage else {
        return PixelRect::full(width, height);
    };
    let s = scale.max(0.25) as f32;
    let x0 = ((dmg.x - 1.0) * s).floor().clamp(0.0, width as f32) as u32;
    let y0 = ((dmg.y - 1.0) * s).floor().clamp(0.0, height as f32) as u32;
    let x1 = ((dmg.right() + 1.0) * s)
        .ceil()
        .clamp(x0 as f32, width as f32) as u32;
    let y1 = ((dmg.bottom() + 1.0) * s)
        .ceil()
        .clamp(y0 as f32, height as f32) as u32;
    let rw = x1.saturating_sub(x0);
    let rh = y1.saturating_sub(y0);
    if rw == 0 || rh == 0 {
        PixelRect::full(width, height)
    } else {
        PixelRect {
            x: x0,
            y: y0,
            width: rw,
            height: rh,
        }
    }
}

#[cfg_attr(target_os = "windows", allow(dead_code))]
pub(crate) fn distinct_rects(curr: PixelRect, prev: Option<PixelRect>) -> [Option<PixelRect>; 2] {
    let Some(p) = prev else {
        return [Some(curr), None];
    };
    if curr.contains(p) {
        return [Some(curr), None];
    }
    if p.contains(curr) {
        return [Some(p), None];
    }
    let u = curr.union(p);
    if u.byte_len() <= curr.byte_len() + p.byte_len() {
        [Some(u), None]
    } else {
        [Some(p), Some(curr)]
    }
}

pub(crate) fn copy_rgba_to_bgra_rect(
    src_rgba: &[u8],
    src_width: u32,
    dst_bgra: &mut [u8],
    dst_stride_bytes: usize,
    rect: PixelRect,
) -> usize {
    let src_stride = (src_width as usize) * 4;
    let cols = rect.width as usize;
    let row_bytes = cols * 4;
    for row in 0..rect.height as usize {
        let y = rect.y as usize + row;
        let s_off = y * src_stride + (rect.x as usize) * 4;
        let d_off = y * dst_stride_bytes + (rect.x as usize) * 4;
        swizzle_row(
            &src_rgba[s_off..s_off + row_bytes],
            &mut dst_bgra[d_off..d_off + row_bytes],
        );
    }
    rect.byte_len()
}

#[allow(dead_code)]
pub(crate) fn copy_rgba_to_bgra_packed(
    src_rgba: &[u8],
    src_width: u32,
    dst_bgra: &mut Vec<u8>,
    rect: PixelRect,
) -> usize {
    let total = rect.byte_len();
    dst_bgra.resize(total, 0);
    let src_stride = (src_width as usize) * 4;
    let row_bytes = (rect.width as usize) * 4;
    for row in 0..rect.height as usize {
        let y = rect.y as usize + row;
        let s_off = y * src_stride + (rect.x as usize) * 4;
        let d_off = row * row_bytes;
        swizzle_row(
            &src_rgba[s_off..s_off + row_bytes],
            &mut dst_bgra[d_off..d_off + row_bytes],
        );
    }
    total
}

#[inline]
fn swizzle_row(src: &[u8], dst: &mut [u8]) {
    for (s, d) in src
        .as_chunks::<4>()
        .0
        .iter()
        .zip(dst.as_chunks_mut::<4>().0.iter_mut())
    {
        d[0] = s[2];
        d[1] = s[1];
        d[2] = s[0];
        d[3] = s[3];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dirty_rect_reduces_bytes_and_handles_ping_pong() {
        let r = logical_damage_to_pixels(Some(Rect::new(20.0, 20.0, 16.0, 16.0)), 840, 500, 2.0);
        assert_eq!(
            r,
            PixelRect {
                x: 38,
                y: 38,
                width: 36,
                height: 36
            }
        );
        assert_eq!(distinct_rects(r, Some(r)), [Some(r), None]);
        let far = PixelRect {
            x: 700,
            y: 400,
            width: 32,
            height: 32,
        };
        assert_eq!(distinct_rects(far, Some(r)), [Some(r), Some(far)]);

        let src = [10u8, 20, 30, 255].repeat(8 * 8);
        let mut dst = vec![0u8; 8 * 8 * 4];
        let copied = copy_rgba_to_bgra_rect(
            &src,
            8,
            &mut dst,
            32,
            PixelRect {
                x: 2,
                y: 2,
                width: 2,
                height: 2,
            },
        );
        assert_eq!(copied, 16);
        assert_eq!(&dst[(2 * 8 + 2) * 4..(2 * 8 + 3) * 4], &[30, 20, 10, 255]);
        assert_eq!(&dst[0..4], &[0, 0, 0, 0]);
    }
}
