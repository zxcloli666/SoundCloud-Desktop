pub fn gaussian_blur_rgba(pixels: &mut [u8], width: usize, height: usize, sigma: f32) {
    if sigma < 0.3 || width == 0 || height == 0 || pixels.len() < width * height * 4 {
        return;
    }
    let boxes = box_sizes_for_gauss(sigma, 3);
    let mut tmp = vec![0u8; width * height * 4];
    let mut acc = vec![0u32; width * 4];
    for size in boxes {
        let r = (size - 1) / 2;
        if r == 0 {
            continue;
        }
        box_blur_h_rgba(pixels, &mut tmp, width, height, r);
        box_blur_v_rgba(&tmp, pixels, &mut acc, width, height, r);
    }
}

pub fn gaussian_blur_alpha(alpha: &mut [u8], width: usize, height: usize, sigma: f32) {
    if sigma < 0.3 || width == 0 || height == 0 || alpha.len() < width * height {
        return;
    }
    let boxes = box_sizes_for_gauss(sigma, 3);
    let mut tmp = vec![0u8; width * height];
    let mut acc = vec![0u32; width];
    for size in boxes {
        let r = (size - 1) / 2;
        if r == 0 {
            continue;
        }
        box_blur_h_alpha(alpha, &mut tmp, width, height, r);
        box_blur_v_alpha(&tmp, alpha, &mut acc, width, height, r);
    }
}

fn box_sizes_for_gauss(sigma: f32, passes: usize) -> [usize; 3] {
    let n = passes as f32;
    let w_ideal = ((12.0 * sigma * sigma / n) + 1.0).sqrt();
    let mut wl = w_ideal.floor() as usize;
    if wl.is_multiple_of(2) {
        wl = wl.saturating_sub(1);
    }
    let wl = wl.max(1);
    let wu = wl + 2;
    let m_ideal =
        (12.0 * sigma * sigma - n * (wl as f32) * (wl as f32) - 4.0 * n * (wl as f32) - 3.0 * n)
            / (-4.0 * (wl as f32) - 4.0);
    let m = m_ideal.round().clamp(0.0, n) as usize;
    [
        if 0 < m { wl } else { wu },
        if 1 < m { wl } else { wu },
        if 2 < m { wl } else { wu },
    ]
}

#[inline]
fn recip24(diam: u32) -> u64 {
    ((1u64 << 24) + (u64::from(diam) / 2)) / u64::from(diam)
}

#[inline]
fn div_recip(acc: u32, inv: u64) -> u8 {
    ((u64::from(acc) * inv + (1u64 << 23)) >> 24).min(255) as u8
}

fn box_blur_h_rgba(src: &[u8], dst: &mut [u8], w: usize, h: usize, r: usize) {
    let inv = recip24((r * 2 + 1) as u32);
    let stride = w * 4;
    let mid_start = (r + 1).min(w);
    let mid_end = w.saturating_sub(r).max(mid_start);
    for y in 0..h {
        let srow = &src[y * stride..(y + 1) * stride];
        let drow = &mut dst[y * stride..(y + 1) * stride];
        let first = [
            u32::from(srow[0]),
            u32::from(srow[1]),
            u32::from(srow[2]),
            u32::from(srow[3]),
        ];
        let last_off = (w - 1) * 4;
        let last = [
            u32::from(srow[last_off]),
            u32::from(srow[last_off + 1]),
            u32::from(srow[last_off + 2]),
            u32::from(srow[last_off + 3]),
        ];
        let mut acc = [
            first[0] * (r as u32 + 1),
            first[1] * (r as u32 + 1),
            first[2] * (r as u32 + 1),
            first[3] * (r as u32 + 1),
        ];
        for j in 1..=r {
            let o = j.min(w - 1) * 4;
            acc[0] += u32::from(srow[o]);
            acc[1] += u32::from(srow[o + 1]);
            acc[2] += u32::from(srow[o + 2]);
            acc[3] += u32::from(srow[o + 3]);
        }
        drow[0] = div_recip(acc[0], inv);
        drow[1] = div_recip(acc[1], inv);
        drow[2] = div_recip(acc[2], inv);
        drow[3] = div_recip(acc[3], inv);
        for x in 1..mid_start {
            let ri = (x + r).min(w - 1) * 4;
            acc[0] = acc[0] + u32::from(srow[ri]) - first[0];
            acc[1] = acc[1] + u32::from(srow[ri + 1]) - first[1];
            acc[2] = acc[2] + u32::from(srow[ri + 2]) - first[2];
            acc[3] = acc[3] + u32::from(srow[ri + 3]) - first[3];
            let o = x * 4;
            drow[o] = div_recip(acc[0], inv);
            drow[o + 1] = div_recip(acc[1], inv);
            drow[o + 2] = div_recip(acc[2], inv);
            drow[o + 3] = div_recip(acc[3], inv);
        }
        for x in mid_start..mid_end {
            let ri = (x + r) * 4;
            let li = (x - r - 1) * 4;
            acc[0] = acc[0] + u32::from(srow[ri]) - u32::from(srow[li]);
            acc[1] = acc[1] + u32::from(srow[ri + 1]) - u32::from(srow[li + 1]);
            acc[2] = acc[2] + u32::from(srow[ri + 2]) - u32::from(srow[li + 2]);
            acc[3] = acc[3] + u32::from(srow[ri + 3]) - u32::from(srow[li + 3]);
            let o = x * 4;
            drow[o] = div_recip(acc[0], inv);
            drow[o + 1] = div_recip(acc[1], inv);
            drow[o + 2] = div_recip(acc[2], inv);
            drow[o + 3] = div_recip(acc[3], inv);
        }
        for x in mid_end..w {
            let li = x.saturating_sub(r + 1) * 4;
            let lv = if x > r {
                [
                    u32::from(srow[li]),
                    u32::from(srow[li + 1]),
                    u32::from(srow[li + 2]),
                    u32::from(srow[li + 3]),
                ]
            } else {
                first
            };
            acc[0] = acc[0] + last[0] - lv[0];
            acc[1] = acc[1] + last[1] - lv[1];
            acc[2] = acc[2] + last[2] - lv[2];
            acc[3] = acc[3] + last[3] - lv[3];
            let o = x * 4;
            drow[o] = div_recip(acc[0], inv);
            drow[o + 1] = div_recip(acc[1], inv);
            drow[o + 2] = div_recip(acc[2], inv);
            drow[o + 3] = div_recip(acc[3], inv);
        }
    }
}

fn box_blur_v_rgba(src: &[u8], dst: &mut [u8], acc: &mut [u32], w: usize, h: usize, r: usize) {
    let inv = recip24((r * 2 + 1) as u32);
    let stride = w * 4;
    for (a, &v) in acc.iter_mut().zip(src[..stride].iter()) {
        *a = u32::from(v) * (r as u32 + 1);
    }
    for j in 1..=r {
        let row = &src[j.min(h - 1) * stride..(j.min(h - 1) + 1) * stride];
        for (a, &v) in acc.iter_mut().zip(row.iter()) {
            *a += u32::from(v);
        }
    }
    for (d, &a) in dst[..stride].iter_mut().zip(acc.iter()) {
        *d = div_recip(a, inv);
    }
    for y in 1..h {
        let bot = &src[(y + r).min(h - 1) * stride..((y + r).min(h - 1) + 1) * stride];
        let top = &src[y.saturating_sub(r + 1) * stride..(y.saturating_sub(r + 1) + 1) * stride];
        let out = &mut dst[y * stride..(y + 1) * stride];
        for (((a, &b), &t), d) in acc
            .iter_mut()
            .zip(bot.iter())
            .zip(top.iter())
            .zip(out.iter_mut())
        {
            *a = *a + u32::from(b) - u32::from(t);
            *d = div_recip(*a, inv);
        }
    }
}

fn box_blur_h_alpha(src: &[u8], dst: &mut [u8], w: usize, h: usize, r: usize) {
    let inv = recip24((r * 2 + 1) as u32);
    let mid_start = (r + 1).min(w);
    let mid_end = w.saturating_sub(r).max(mid_start);
    for y in 0..h {
        let srow = &src[y * w..(y + 1) * w];
        let drow = &mut dst[y * w..(y + 1) * w];
        let first = u32::from(srow[0]);
        let last = u32::from(srow[w - 1]);
        let mut acc = first * (r as u32 + 1);
        for j in 1..=r {
            acc += u32::from(srow[j.min(w - 1)]);
        }
        drow[0] = div_recip(acc, inv);
        for x in 1..mid_start {
            acc = acc + u32::from(srow[(x + r).min(w - 1)]) - first;
            drow[x] = div_recip(acc, inv);
        }
        for x in mid_start..mid_end {
            acc = acc + u32::from(srow[x + r]) - u32::from(srow[x - r - 1]);
            drow[x] = div_recip(acc, inv);
        }
        for x in mid_end..w {
            let lv = if x > r {
                u32::from(srow[x - r - 1])
            } else {
                first
            };
            acc = acc + last - lv;
            drow[x] = div_recip(acc, inv);
        }
    }
}

fn box_blur_v_alpha(src: &[u8], dst: &mut [u8], acc: &mut [u32], w: usize, h: usize, r: usize) {
    let inv = recip24((r * 2 + 1) as u32);
    for (a, &v) in acc.iter_mut().zip(src[..w].iter()) {
        *a = u32::from(v) * (r as u32 + 1);
    }
    for j in 1..=r {
        let row = &src[j.min(h - 1) * w..(j.min(h - 1) + 1) * w];
        for (a, &v) in acc.iter_mut().zip(row.iter()) {
            *a += u32::from(v);
        }
    }
    for (d, &a) in dst[..w].iter_mut().zip(acc.iter()) {
        *d = div_recip(a, inv);
    }
    for y in 1..h {
        let bot = &src[(y + r).min(h - 1) * w..((y + r).min(h - 1) + 1) * w];
        let top = &src[y.saturating_sub(r + 1) * w..(y.saturating_sub(r + 1) + 1) * w];
        let out = &mut dst[y * w..(y + 1) * w];
        for (((a, &b), &t), d) in acc
            .iter_mut()
            .zip(bot.iter())
            .zip(top.iter())
            .zip(out.iter_mut())
        {
            *a = *a + u32::from(b) - u32::from(t);
            *d = div_recip(*a, inv);
        }
    }
}
