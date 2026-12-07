use std::io::Cursor;
use std::path::Path;

use image::{ImageFormat, Rgba, RgbaImage};
use scd_paint::{Color, Palette, Renderer};

pub const WIDTH: f32 = 420.0;
pub const HEIGHT: f32 = 250.0;

const ICON_PLAY: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill="#ffffff" d="M8 5v14l11-7z"/></svg>"##;
const ICON_GAME: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill="#ffffff" d="M6 9h12a3 3 0 0 1 3 3v3a3 3 0 0 1-3 3h-1.5l-2-2h-5l-2 2H6a3 3 0 0 1-3-3v-3a3 3 0 0 1 3-3zm2 2v1.5H6.5V14H8v1.5h1.5V14H11v-1.5H9.5V11H8zm7.5 1a1 1 0 1 0 0 2 1 1 0 0 0 0-2zm2 2a1 1 0 1 0 0 2 1 1 0 0 0 0-2z"/></svg>"##;
const STICKER_STAR: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32"><defs><linearGradient id="g" x1="0" y1="0" x2="1" y2="1"><stop offset="0%" stop-color="#ff8ec6"/><stop offset="100%" stop-color="#ff3d8d"/></linearGradient></defs><path fill="url(#g)" stroke="#ffffff" stroke-width="2" stroke-linejoin="round" d="M16 3l3.8 7.8 8.6 1.2-6.2 6 1.5 8.5L16 22.4 8.3 26.5l1.5-8.5-6.2-6 8.6-1.2z"/></svg>"##;

pub fn load_demo_assets(renderer: &mut Renderer) {
    let fonts_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../scd-paint/tests/fixtures/fonts");
    for name in [
        "test-sans-regular.ttf",
        "test-sans-bold.ttf",
        "test-cjk.ttf",
        "test-emoji.ttf",
    ] {
        let p = fonts_dir.join(name);
        if p.exists() {
            let _ = renderer.fonts().load_font_file(&p);
        }
    }
    renderer.fonts().set_sans_serif_family("Roboto");

    let mut img = RgbaImage::new(128, 128);
    for y in 0..128u32 {
        for x in 0..128u32 {
            let fy = y as f32 / 128.0;
            let dx = x as f32 - 64.0;
            let dy = y as f32 - 56.0;
            let d = (dx * dx + dy * dy).sqrt();
            let px = if d < 32.0 {
                let t = (dy + 32.0) / 64.0;
                [255, (210.0 - t * 140.0) as u8, (90.0 - t * 50.0) as u8, 255]
            } else if fy > 0.68 && (x + y) % 10 == 0 {
                [255, 95, 55, 255]
            } else {
                [
                    (24.0 + fy * 38.0) as u8,
                    (14.0 + fy * 20.0) as u8,
                    (60.0 + (1.0 - fy) * 55.0) as u8,
                    255,
                ]
            };
            img.put_pixel(x, y, Rgba(px));
        }
    }
    let mut png = Cursor::new(Vec::new());
    img.write_to(&mut png, ImageFormat::Png).unwrap();
    renderer
        .cache()
        .insert_encoded("cover", png.get_ref())
        .unwrap();
    renderer.cache().insert_svg("play", ICON_PLAY).unwrap();
    renderer.cache().insert_svg("game", ICON_GAME).unwrap();
    renderer.cache().insert_svg("star", STICKER_STAR).unwrap();
}

pub fn demo_palette() -> Palette {
    Palette::default()
        .with_named("ok", Color::rgb(34, 197, 94))
        .with_named("warn", Color::rgb(245, 190, 50))
}
