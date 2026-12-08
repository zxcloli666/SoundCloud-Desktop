use std::path::Path;

use image::{Rgba, RgbaImage, imageops};

pub(crate) fn build_contact_sheet(out_dir: &Path, mockups_dir: &Path) {
    let pairs: &[(&str, &str)] = &[
        ("mini-normal.png", "normal.png"),
        ("mini-game.png", "game-compact.png"),
        ("mini-clickthrough.png", "click-through.png"),
    ];
    let extras = [
        "game-full.png",
        "click-through-full.png",
        "click-through-ru.png",
        "click-through-full-ru.png",
        "click-through-macos.png",
        "gnome-no-ontop.png",
        "nothing-playing.png",
        "long-ru-title.png",
        "ru.png",
        "game-compact-ru.png",
        "bonbon-colors.png",
    ];

    let pad = 28u32;
    let col_w = 1040u32;
    let total_w = col_w * 2 + pad * 3;
    let mut rows: Vec<(RgbaImage, RgbaImage)> = Vec::new();

    for &(mock_name, render_name) in pairs {
        let mock = load_rgba(&mockups_dir.join(mock_name));
        let ren = stage_on_backdrop(
            &load_rgba(&out_dir.join(render_name)),
            mock.width(),
            mock.height(),
            true,
        );
        rows.push((mock, ren));
    }

    for pair in extras.chunks(2) {
        let left_raw = load_rgba(&out_dir.join(pair[0]));
        let left = stage_on_backdrop(
            &left_raw,
            col_w,
            left_raw.height() + 120,
            !pair[0].contains("bonbon"),
        );
        let right = if let Some(rname) = pair.get(1) {
            let right_raw = load_rgba(&out_dir.join(rname));
            stage_on_backdrop(
                &right_raw,
                col_w,
                right_raw.height() + 120,
                !rname.contains("bonbon"),
            )
        } else {
            RgbaImage::from_pixel(col_w, left.height(), Rgba([18, 20, 28, 255]))
        };
        rows.push((left, right));
    }

    let total_h: u32 = rows
        .iter()
        .map(|(a, b)| a.height().max(b.height()) + pad)
        .sum::<u32>()
        + pad;
    let mut sheet = RgbaImage::from_pixel(total_w, total_h, Rgba([10, 12, 18, 255]));
    let mut y = pad;
    for (left, right) in rows {
        let row_h = left.height().max(right.height());
        let lx = pad + (col_w.saturating_sub(left.width())) / 2;
        let ly = y + (row_h.saturating_sub(left.height())) / 2;
        imageops::overlay(&mut sheet, &left, i64::from(lx), i64::from(ly));
        let rx = pad * 2 + col_w + (col_w.saturating_sub(right.width())) / 2;
        let ry = y + (row_h.saturating_sub(right.height())) / 2;
        imageops::overlay(&mut sheet, &right, i64::from(rx), i64::from(ry));
        y += row_h + pad;
    }

    let dest = out_dir.join("contact-sheet.png");
    sheet.save(&dest).expect("save contact-sheet.png");
    println!("wrote {} ({}x{})", dest.display(), total_w, total_h);
}

fn load_rgba(path: &Path) -> RgbaImage {
    image::open(path)
        .unwrap_or_else(|e| panic!("open {}: {e}", path.display()))
        .to_rgba8()
}

fn stage_on_backdrop(fg: &RgbaImage, w: u32, h: u32, dark: bool) -> RgbaImage {
    let mut bg = RgbaImage::new(w, h);
    for (x, y, px) in bg.enumerate_pixels_mut() {
        let fy = y as f32 / h.max(1) as f32;
        let fx = x as f32 / w.max(1) as f32;
        if dark {
            let r = (16.0 + fx * 16.0 + (1.0 - fy) * 14.0) as u8;
            let g = (20.0 + fx * 14.0 + (1.0 - fy) * 18.0) as u8;
            let b = (30.0 + fx * 20.0 + (1.0 - fy) * 22.0) as u8;
            *px = Rgba([r, g, b, 255]);
        } else {
            let r = (232.0 + fx * 12.0) as u8;
            let g = (228.0 + (1.0 - fy) * 14.0) as u8;
            let b = (240.0 + fx * 8.0) as u8;
            *px = Rgba([r, g, b, 255]);
        }
    }
    let ox = i64::from(w.saturating_sub(fg.width()) / 2);
    let oy = i64::from(h.saturating_sub(fg.height()) / 2);
    imageops::overlay(&mut bg, fg, ox, oy);
    bg
}
