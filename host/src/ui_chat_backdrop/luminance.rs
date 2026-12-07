use image::imageops::FilterType;

use super::presets::{BackdropLuminance, UNKNOWN_LIGHT};

const WIDTH: u32 = 48;
const HEIGHT: u32 = 27;

fn linear(value: u8) -> f64 {
    let c = f64::from(value) / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

pub fn measure_bytes(bytes: &[u8]) -> Option<BackdropLuminance> {
    let img = image::load_from_memory(bytes).ok()?;
    let small = img
        .resize_exact(WIDTH, HEIGHT, FilterType::Triangle)
        .to_rgb8();
    let mut values = Vec::with_capacity((WIDTH * HEIGHT) as usize);
    for px in small.pixels() {
        let l = 0.2126 * linear(px[0]) + 0.7152 * linear(px[1]) + 0.0722 * linear(px[2]);
        values.push(l);
    }
    if values.is_empty() {
        return Some(UNKNOWN_LIGHT);
    }
    values.sort_by(f64::total_cmp);
    let len = values.len();
    let mean = values.iter().sum::<f64>() / len as f64;
    let low = values[(len * 10) / 100];
    let high = values[((len * 90) / 100).min(len - 1)];
    Some(BackdropLuminance { mean, low, high })
}

#[cfg(test)]
mod tests {
    use image::{ImageBuffer, Rgb};

    use super::measure_bytes;

    #[test]
    fn measures_solid_black_and_white_images() {
        let mut black_bytes = Vec::new();
        let black: ImageBuffer<Rgb<u8>, Vec<u8>> = ImageBuffer::from_pixel(16, 16, Rgb([0, 0, 0]));
        black
            .write_to(
                &mut std::io::Cursor::new(&mut black_bytes),
                image::ImageFormat::Png,
            )
            .unwrap();
        let dark = measure_bytes(&black_bytes).unwrap();
        assert!(dark.mean < 0.001);
        assert!(dark.high < 0.001);

        let mut white_bytes = Vec::new();
        let white: ImageBuffer<Rgb<u8>, Vec<u8>> =
            ImageBuffer::from_pixel(16, 16, Rgb([255, 255, 255]));
        white
            .write_to(
                &mut std::io::Cursor::new(&mut white_bytes),
                image::ImageFormat::Png,
            )
            .unwrap();
        let bright = measure_bytes(&white_bytes).unwrap();
        assert!(bright.mean > 0.99);
        assert!(bright.low > 0.99);
    }
}
