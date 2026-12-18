use std::cell::RefCell;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
mod linux_draw;
#[cfg(target_os = "linux")]
mod linux_occlusion;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
mod macos_view;
pub(crate) mod occlusion;
#[cfg(windows)]
mod windows;
#[cfg(windows)]
mod windows_hooks;
#[cfg(windows)]
mod windows_paint;
#[cfg(windows)]
mod windows_subclass;
#[cfg(windows)]
mod windows_zorder;

#[cfg(target_os = "linux")]
pub use self::linux::{PlatformSnapshotLayer, SnapshotImage};
#[cfg(target_os = "macos")]
pub use self::macos::{PlatformSnapshotLayer, SnapshotImage};
#[cfg(windows)]
pub use self::windows::{OFFSCREEN_GAP_PX, PlatformSnapshotLayer, SnapshotImage};

#[derive(Debug, Clone, Copy)]
pub enum OverlayInput {
    Move(f32, f32),
    Down(f32, f32),
    Up(f32, f32),
    #[cfg_attr(target_os = "macos", allow(dead_code))]
    Leave,
    RetryKey,
    CloseKey,
}

thread_local! {
    static PENDING_SNAPSHOT: RefCell<Option<(u64, SnapshotImage)>> = const { RefCell::new(None) };
}

pub(crate) fn store_pending_snapshot(seq: u64, image: SnapshotImage) {
    PENDING_SNAPSHOT.with(|slot| {
        *slot.borrow_mut() = Some((seq, image));
    });
}

pub fn take_pending_snapshot(seq: u64) -> Option<SnapshotImage> {
    PENDING_SNAPSHOT.with(|slot| {
        let matches = slot.borrow().as_ref().is_some_and(|(s, _)| *s == seq);
        if matches {
            slot.borrow_mut().take().map(|(_, img)| img)
        } else {
            None
        }
    })
}

pub fn drop_pending_snapshot() {
    PENDING_SNAPSHOT.with(|slot| {
        *slot.borrow_mut() = None;
    });
}

pub fn fit_rect(src_w: u32, src_h: u32, dst_w: u32, dst_h: u32) -> (i32, i32, i32, i32) {
    if src_w == 0 || src_h == 0 || dst_w == 0 || dst_h == 0 {
        return (0, 0, 0, 0);
    }
    if src_w == dst_w && src_h == dst_h {
        return (0, 0, dst_w as i32, dst_h as i32);
    }
    let sx = f64::from(dst_w) / f64::from(src_w);
    let sy = f64::from(dst_h) / f64::from(src_h);
    let scale = sx.min(sy);
    let fit_w = (f64::from(src_w) * scale).round().max(1.0) as i32;
    let fit_h = (f64::from(src_h) * scale).round().max(1.0) as i32;
    let x = ((dst_w as i32) - fit_w) / 2;
    let y = ((dst_h as i32) - fit_h) / 2;
    (x, y, fit_w, fit_h)
}

#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) fn scale_bgra_aspect_fit(
    src: &[u8],
    src_w: u32,
    src_h: u32,
    dst: &mut [u8],
    dst_w: u32,
    dst_h: u32,
    bg_rgba: (u8, u8, u8, u8),
) {
    let bg_px = [bg_rgba.2, bg_rgba.1, bg_rgba.0, 255u8];
    for chunk in dst.as_chunks_mut::<4>().0 {
        *chunk = bg_px;
    }
    if src_w == 0 || src_h == 0 || dst_w == 0 || dst_h == 0 {
        return;
    }
    let expected_src = (src_w as usize)
        .saturating_mul(src_h as usize)
        .saturating_mul(4);
    let expected_dst = (dst_w as usize)
        .saturating_mul(dst_h as usize)
        .saturating_mul(4);
    if src.len() < expected_src || dst.len() < expected_dst {
        return;
    }
    let (ox, oy, fw, fh) = fit_rect(src_w, src_h, dst_w, dst_h);
    if fw <= 0 || fh <= 0 {
        return;
    }
    let fw_u = fw as u32;
    let fh_u = fh as u32;
    let ox_i = ox.max(0) as u32;
    let oy_i = oy.max(0) as u32;
    let max_x = fw_u.min(dst_w.saturating_sub(ox_i));
    let max_y = fh_u.min(dst_h.saturating_sub(oy_i));
    let src_stride = (src_w as usize) * 4;
    let dst_stride = (dst_w as usize) * 4;

    for dy in 0..max_y {
        let sy_f = ((f64::from(dy) + 0.5) * f64::from(src_h) / f64::from(fh_u) - 0.5)
            .clamp(0.0, f64::from(src_h - 1));
        let y0 = sy_f.floor() as u32;
        let y1 = (y0 + 1).min(src_h - 1);
        let wy = sy_f - f64::from(y0);
        let row0 = (y0 as usize) * src_stride;
        let row1 = (y1 as usize) * src_stride;
        let dst_row = ((oy_i + dy) as usize) * dst_stride;

        for dx in 0..max_x {
            let sx_f = ((f64::from(dx) + 0.5) * f64::from(src_w) / f64::from(fw_u) - 0.5)
                .clamp(0.0, f64::from(src_w - 1));
            let x0 = sx_f.floor() as u32;
            let x1 = (x0 + 1).min(src_w - 1);
            let wx = sx_f - f64::from(x0);
            let i00 = row0 + (x0 as usize) * 4;
            let i10 = row0 + (x1 as usize) * 4;
            let i01 = row1 + (x0 as usize) * 4;
            let i11 = row1 + (x1 as usize) * 4;
            let out = dst_row + ((ox_i + dx) as usize) * 4;
            for c in 0..3 {
                let top = f64::from(src[i00 + c]) * (1.0 - wx) + f64::from(src[i10 + c]) * wx;
                let bot = f64::from(src[i01 + c]) * (1.0 - wx) + f64::from(src[i11 + c]) * wx;
                dst[out + c] = (top * (1.0 - wy) + bot * wy).round().clamp(0.0, 255.0) as u8;
            }
            dst[out + 3] = 255;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::scale_bgra_aspect_fit;

    #[test]
    fn scale_bgra_fills_theme_bg_and_sets_opaque_alpha() {
        let src = [
            10u8, 20, 30, 255, 10, 20, 30, 255, 10, 20, 30, 255, 10, 20, 30, 255,
        ];
        let mut dst = vec![0u8; 4 * 2 * 4];
        scale_bgra_aspect_fit(&src, 2, 2, &mut dst, 4, 2, (100, 150, 200, 255));
        assert_eq!(&dst[0..4], &[200, 150, 100, 255]);
        assert_eq!(&dst[4..8], &[10, 20, 30, 255]);
        assert_eq!(&dst[8..12], &[10, 20, 30, 255]);
        assert_eq!(&dst[12..16], &[200, 150, 100, 255]);
        assert!(dst.as_chunks::<4>().0.iter().all(|px| px[3] == 255));
    }
}
