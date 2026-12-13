#![allow(dead_code)]

use std::io::Cursor;
use std::path::{Path, PathBuf};

use image::{ImageFormat, Rgba, RgbaImage};
use scd_paint::Renderer;

pub const ICON_PLAY_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill="#ffffff" d="M8 5v14l11-7z"/></svg>"##;

pub const STICKER_STAR_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32">
<defs><linearGradient id="g" x1="0" y1="0" x2="1" y2="1"><stop offset="0%" stop-color="#ff8ec6"/><stop offset="100%" stop-color="#ff3d8d"/></linearGradient></defs>
<path fill="url(#g)" stroke="#ffffff" stroke-width="2" stroke-linejoin="round" d="M16 3l3.8 7.8 8.6 1.2-6.2 6 1.5 8.5L16 22.4 8.3 26.5l1.5-8.5-6.2-6 8.6-1.2z"/>
</svg>"##;

pub fn bundled_renderer() -> Renderer {
    let mut r = Renderer::without_system_fonts();
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/fonts");
    r.fonts()
        .load_font_file(dir.join("test-sans-regular.ttf"))
        .expect("regular font");
    r.fonts()
        .load_font_file(dir.join("test-sans-bold.ttf"))
        .expect("bold font");
    r.fonts()
        .load_font_file(dir.join("test-cjk.ttf"))
        .expect("cjk font");
    r.fonts()
        .load_font_file(dir.join("test-emoji.ttf"))
        .expect("emoji font");
    r.fonts().set_sans_serif_family("Roboto");
    r.fonts().set_monospace_family("Roboto");
    r
}

pub fn make_cover_rgba(size: u32) -> RgbaImage {
    let mut img = RgbaImage::new(size, size);
    let cx = size as f32 * 0.5;
    let cy = size as f32 * 0.44;
    let radius = size as f32 * 0.27;
    for y in 0..size {
        for x in 0..size {
            let fy = y as f32 / size as f32;
            let mut r = (24.0 + fy * 42.0) as u8;
            let mut g = (14.0 + fy * 22.0) as u8;
            let mut b = (56.0 + (1.0 - fy) * 58.0) as u8;
            let dx = x as f32 - cx;
            let dy = y as f32 - cy;
            let d = (dx * dx + dy * dy).sqrt();
            if d < radius {
                let t = (dy + radius) / (2.0 * radius);
                r = 255;
                g = (210.0 - t * 145.0).clamp(40.0, 220.0) as u8;
                b = (90.0 - t * 50.0).clamp(20.0, 120.0) as u8;
            } else if fy > 0.68 {
                r = 34;
                g = 18;
                b = 48;
                if (x + y) % 12 == 0 {
                    r = 255;
                    g = 90;
                    b = 50;
                }
            }
            img.put_pixel(x, y, Rgba([r, g, b, 255]));
        }
    }
    img
}

pub fn encode_image_bytes(img: &RgbaImage, format: ImageFormat) -> Vec<u8> {
    let mut buf = Cursor::new(Vec::new());
    if format == ImageFormat::Jpeg {
        image::DynamicImage::ImageRgba8(img.clone())
            .to_rgb8()
            .write_to(&mut buf, format)
            .expect("encode jpeg");
    } else {
        img.write_to(&mut buf, format).expect("encode image");
    }
    buf.into_inner()
}

pub fn golden_path(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/golden")
        .join(format!("{name}.png"))
}

pub fn assert_golden(name: &str, rendered_png: &[u8], max_channel_diff: u8, max_bad_ratio: f64) {
    let path = golden_path(name);
    if std::env::var_os("SCD_UPDATE_GOLDEN").is_some() {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).expect("create golden dir");
        }
        std::fs::write(&path, rendered_png).expect("write golden");
        return;
    }
    let expected_bytes =
        std::fs::read(&path).unwrap_or_else(|_| panic!("missing golden file {}", path.display()));
    let actual = decode_png(rendered_png);
    let expected = decode_png(&expected_bytes);
    assert_eq!(actual.0, expected.0, "width mismatch for {name}");
    assert_eq!(actual.1, expected.1, "height mismatch for {name}");
    let total = (actual.0 as usize) * (actual.1 as usize);
    let mut bad = 0usize;
    let mut worst = 0u8;
    for (a, e) in actual
        .2
        .as_chunks::<4>()
        .0
        .iter()
        .zip(expected.2.as_chunks::<4>().0.iter())
    {
        let diff = a[0]
            .abs_diff(e[0])
            .max(a[1].abs_diff(e[1]))
            .max(a[2].abs_diff(e[2]))
            .max(a[3].abs_diff(e[3]));
        worst = worst.max(diff);
        if diff > max_channel_diff {
            bad += 1;
        }
    }
    let ratio = bad as f64 / total.max(1) as f64;
    assert!(
        ratio <= max_bad_ratio,
        "golden mismatch for {name}: {bad}/{total} pixels ({:.4}%) exceed diff {max_channel_diff} (worst {worst})",
        ratio * 100.0
    );
}

fn decode_png(bytes: &[u8]) -> (u32, u32, Vec<u8>) {
    let decoder = png::Decoder::new(Cursor::new(bytes));
    let mut reader = decoder.read_info().expect("png info");
    let mut buf = vec![0u8; reader.output_buffer_size().expect("png buf size")];
    let info = reader.next_frame(&mut buf).expect("png frame");
    buf.truncate(info.buffer_size());
    (info.width, info.height, buf)
}
