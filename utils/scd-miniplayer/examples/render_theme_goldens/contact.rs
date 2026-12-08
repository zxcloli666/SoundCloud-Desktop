use std::path::Path;

use image::{Rgba, RgbaImage, imageops};

const STATES: &[&str] = &[
    "normal",
    "game-compact",
    "game-full",
    "play-hover",
    "play-pressed",
];

pub(crate) fn build_contact_sheet(out_dir: &Path, mockup_png: &Path, themes: &[&str]) {
    let pad = 24u32;
    let cell_w = 460u32;
    let cell_h = 320u32;
    let grid_w = cell_w * STATES.len() as u32 + pad * (STATES.len() as u32 + 1);

    let mock_raw = load_rgba(mockup_png);
    let bonbon_raw = load_rgba(&out_dir.join("bonbon-normal.png"));
    let hero_cell_w = (grid_w - pad * 3) / 2;
    let hero_h = 660u32;
    let mock_fit = fit_inside(&mock_raw, hero_cell_w - 40, hero_h - 40);
    let bonbon_fit = fit_inside(&bonbon_raw, hero_cell_w - 40, hero_h - 40);
    let hero_left = stage(&mock_fit, hero_cell_w, hero_h, true);
    let hero_right = stage(&bonbon_fit, hero_cell_w, hero_h, true);

    let total_h = pad + hero_h + pad + (cell_h + pad) * themes.len() as u32;
    let mut sheet = RgbaImage::from_pixel(grid_w, total_h, Rgba([12, 13, 20, 255]));

    imageops::overlay(&mut sheet, &hero_left, i64::from(pad), i64::from(pad));
    imageops::overlay(
        &mut sheet,
        &hero_right,
        i64::from(pad * 2 + hero_cell_w),
        i64::from(pad),
    );

    let mut y = pad * 2 + hero_h;
    for &id in themes {
        let light = id == "bonbon";
        for (col, &state) in STATES.iter().enumerate() {
            let img = load_rgba(&out_dir.join(format!("{id}-{state}.png")));
            let fitted = fit_inside(&img, cell_w - 28, cell_h - 28);
            let tile = stage(&fitted, cell_w, cell_h, light);
            let x = pad + col as u32 * (cell_w + pad);
            imageops::overlay(&mut sheet, &tile, i64::from(x), i64::from(y));
        }
        y += cell_h + pad;
    }

    let dest = out_dir.join("contact-sheet.png");
    sheet.save(&dest).expect("save contact-sheet.png");
    println!("wrote {} ({}x{})", dest.display(), grid_w, total_h);
}

fn load_rgba(path: &Path) -> RgbaImage {
    image::open(path)
        .unwrap_or_else(|e| panic!("open {}: {e}", path.display()))
        .to_rgba8()
}

fn fit_inside(img: &RgbaImage, max_w: u32, max_h: u32) -> RgbaImage {
    if img.width() <= max_w && img.height() <= max_h {
        return img.clone();
    }
    let sx = max_w as f32 / img.width().max(1) as f32;
    let sy = max_h as f32 / img.height().max(1) as f32;
    let s = sx.min(sy);
    let nw = ((img.width() as f32 * s).round() as u32).max(1);
    let nh = ((img.height() as f32 * s).round() as u32).max(1);
    imageops::resize(img, nw, nh, imageops::FilterType::Lanczos3)
}

fn stage(fg: &RgbaImage, w: u32, h: u32, light: bool) -> RgbaImage {
    let mut bg = RgbaImage::new(w, h);
    for (x, y, px) in bg.enumerate_pixels_mut() {
        let fx = x as f32 / w.max(1) as f32;
        let fy = y as f32 / h.max(1) as f32;
        if light {
            let r = (248.0 - fx * 14.0) as u8;
            let g = (234.0 + fy * 10.0) as u8;
            let b = (246.0 + fx * 8.0) as u8;
            *px = Rgba([r, g, b, 255]);
        } else {
            let r = (18.0 + fx * 12.0 + (1.0 - fy) * 10.0) as u8;
            let g = (20.0 + fx * 12.0 + (1.0 - fy) * 14.0) as u8;
            let b = (32.0 + fx * 18.0 + (1.0 - fy) * 16.0) as u8;
            *px = Rgba([r, g, b, 255]);
        }
    }
    let ox = i64::from(w.saturating_sub(fg.width()) / 2);
    let oy = i64::from(h.saturating_sub(fg.height()) / 2);
    imageops::overlay(&mut bg, fg, ox, oy);
    bg
}
