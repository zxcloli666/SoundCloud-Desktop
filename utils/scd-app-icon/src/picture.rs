use std::io::Cursor;

use image::imageops::{self, FilterType};
use image::{ImageFormat, ImageReader, Limits, RgbaImage};

use crate::{AppIconError, IconRgba};

pub const APP_ICON_EXTENSIONS: [&str; 4] = ["png", "jpg", "jpeg", "webp"];
pub const MAX_BYTES: usize = 16 * 1024 * 1024;
pub const MAX_SIDE: u32 = 4096;
pub const STORED_SIZE: u32 = 512;
pub const TRAY_SIZE: u32 = 64;
pub const WINDOW_SIZE_LINUX: u32 = 256;
pub const WINDOW_SIZE_WINDOWS: u32 = 32;

#[cfg(target_os = "macos")]
pub const DOCK_SIZE: u32 = 512;
#[cfg(target_os = "macos")]
pub const DOCK_INNER: u32 = 412;

const MAX_ALLOC_BYTES: u64 = 64 * 1024 * 1024;
const DEFAULT_PNG: &[u8] = include_bytes!("../../../desktop/src-tauri/icons/icon.png");

pub fn default_png() -> &'static [u8] {
    DEFAULT_PNG
}

pub fn default_image() -> RgbaImage {
    decode(DEFAULT_PNG).expect("embedded icon.png must decode")
}

pub fn decode(bytes: &[u8]) -> Result<RgbaImage, AppIconError> {
    if bytes.is_empty() {
        return Err(AppIconError::Empty);
    }
    if bytes.len() > MAX_BYTES {
        return Err(AppIconError::TooLarge);
    }
    let format = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|error| AppIconError::InvalidImage(error.to_string()))?
        .format()
        .ok_or(AppIconError::UnsupportedFormat)?;
    if !matches!(
        format,
        ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::WebP
    ) {
        return Err(AppIconError::UnsupportedFormat);
    }

    let (width, height) = ImageReader::with_format(Cursor::new(bytes), format)
        .into_dimensions()
        .map_err(|error| AppIconError::InvalidImage(error.to_string()))?;
    if width == 0 || height == 0 {
        return Err(AppIconError::InvalidImage(
            "image has zero dimensions".to_owned(),
        ));
    }
    if width > MAX_SIDE || height > MAX_SIDE {
        return Err(AppIconError::TooLarge);
    }

    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_SIDE);
    limits.max_image_height = Some(MAX_SIDE);
    limits.max_alloc = Some(MAX_ALLOC_BYTES);

    let mut reader = ImageReader::with_format(Cursor::new(bytes), format);
    reader.limits(limits);
    reader
        .decode()
        .map(|image| image.into_rgba8())
        .map_err(|error| AppIconError::InvalidImage(error.to_string()))
}

pub fn prepare(bytes: &[u8]) -> Result<(RgbaImage, Vec<u8>), AppIconError> {
    let decoded = decode(bytes)?;
    let squared = square(&decoded);
    let normalized = if squared.width() > STORED_SIZE {
        fit(&squared, STORED_SIZE)
    } else {
        squared
    };
    let png = encode(&normalized)?;
    Ok((normalized, png))
}

pub fn encode(picture: &RgbaImage) -> Result<Vec<u8>, AppIconError> {
    let mut png = Cursor::new(Vec::new());
    picture
        .write_to(&mut png, ImageFormat::Png)
        .map_err(|error| AppIconError::InvalidImage(error.to_string()))?;
    Ok(png.into_inner())
}

pub fn square(picture: &RgbaImage) -> RgbaImage {
    let (width, height) = picture.dimensions();
    if width == height {
        return picture.clone();
    }
    let side = width.min(height);
    let x = (width - side) / 2;
    let y = (height - side) / 2;
    imageops::crop_imm(picture, x, y, side, side).to_image()
}

pub fn fit(picture: &RgbaImage, size: u32) -> RgbaImage {
    let (width, height) = picture.dimensions();
    if width == size && height == size {
        return picture.clone();
    }
    if width == height {
        return imageops::resize(picture, size, size, FilterType::Lanczos3);
    }
    let squared = square(picture);
    if squared.width() == size {
        return squared;
    }
    imageops::resize(&squared, size, size, FilterType::Lanczos3)
}

pub fn rgba_at(picture: &RgbaImage, size: u32) -> IconRgba {
    let resized = fit(picture, size);
    let (width, height) = resized.dimensions();
    IconRgba {
        rgba: resized.into_raw(),
        width,
        height,
    }
}

#[cfg(any(target_os = "macos", test))]
pub fn with_margin(picture: &RgbaImage, size: u32, inner: u32) -> RgbaImage {
    let mut canvas = RgbaImage::new(size, size);
    let offset = i64::from((size - inner) / 2);
    imageops::replace(&mut canvas, &fit(picture, inner), offset, offset);
    canvas
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;

    fn encode_format(picture: &RgbaImage, format: ImageFormat) -> Vec<u8> {
        let mut out = Cursor::new(Vec::new());
        picture.write_to(&mut out, format).unwrap();
        out.into_inner()
    }

    #[test]
    fn the_margin_is_transparent_and_the_picture_is_centered() {
        let red = RgbaImage::from_pixel(8, 8, Rgba([255, 0, 0, 255]));
        let framed = with_margin(&red, 100, 80);
        assert_eq!(framed.get_pixel(9, 50).0[3], 0);
        assert_eq!(framed.get_pixel(10, 50).0, [255, 0, 0, 255]);
        assert_eq!(framed.get_pixel(89, 50).0, [255, 0, 0, 255]);
        assert_eq!(framed.get_pixel(90, 50).0[3], 0);
    }

    #[test]
    fn default_png_decodes_as_512_square() {
        let image = default_image();
        assert_eq!(image.dimensions(), (512, 512));
    }

    #[test]
    fn refuses_empty_broken_unsupported_and_oversized_inputs() {
        assert_eq!(decode(&[]), Err(AppIconError::Empty));
        assert_eq!(
            decode(b"not a picture"),
            Err(AppIconError::UnsupportedFormat)
        );

        let too_many_bytes = vec![0u8; MAX_BYTES + 1];
        assert_eq!(decode(&too_many_bytes), Err(AppIconError::TooLarge));

        let truncated_png = [137u8, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13];
        assert!(matches!(
            decode(&truncated_png),
            Err(AppIconError::InvalidImage(_))
        ));

        let bmp = [b'B', b'M', 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        assert_eq!(decode(&bmp), Err(AppIconError::UnsupportedFormat));

        let oversized_png = encode(&RgbaImage::new(MAX_SIDE + 1, 1)).unwrap();
        assert_eq!(decode(&oversized_png), Err(AppIconError::TooLarge));
    }

    #[test]
    fn accepts_png_jpeg_and_webp() {
        let sample = RgbaImage::from_pixel(16, 16, Rgba([40, 120, 200, 255]));
        let png = encode_format(&sample, ImageFormat::Png);
        let webp = encode_format(&sample, ImageFormat::WebP);
        let rgb = image::DynamicImage::ImageRgba8(sample).to_rgb8();
        let mut jpeg = Cursor::new(Vec::new());
        rgb.write_to(&mut jpeg, ImageFormat::Jpeg).unwrap();

        for raw in [png, webp, jpeg.into_inner()] {
            let (prepared, out_png) = prepare(&raw).unwrap();
            assert_eq!(prepared.dimensions(), (16, 16));
            assert_eq!(decode(&out_png).unwrap().dimensions(), (16, 16));
        }
    }

    #[test]
    fn crops_non_square_from_center_and_caps_stored_size() {
        let mut wide = RgbaImage::from_pixel(20, 10, Rgba([255, 0, 0, 255]));
        for y in 0..10 {
            for x in 5..15 {
                wide.put_pixel(x, y, Rgba([0, 255, 0, 255]));
            }
        }
        let png = encode(&wide).unwrap();
        let (prepared, _) = prepare(&png).unwrap();
        assert_eq!(prepared.dimensions(), (10, 10));
        assert_eq!(prepared.get_pixel(0, 0).0, [0, 255, 0, 255]);
        assert_eq!(prepared.get_pixel(9, 9).0, [0, 255, 0, 255]);

        let oversized = RgbaImage::from_pixel(600, 600, Rgba([12, 34, 56, 255]));
        let (capped, _) = prepare(&encode(&oversized).unwrap()).unwrap();
        assert_eq!(capped.dimensions(), (STORED_SIZE, STORED_SIZE));

        let tray = rgba_at(&capped, TRAY_SIZE);
        assert_eq!((tray.width, tray.height), (TRAY_SIZE, TRAY_SIZE));
        assert_eq!(tray.rgba.len(), (TRAY_SIZE * TRAY_SIZE * 4) as usize);
    }
}
