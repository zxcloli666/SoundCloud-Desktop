use std::cmp::Ordering;

use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;

use crate::rules::{
    AssetType, ImageSize, compare_versions, image_size, is_clean_text, is_theme_id, is_theme_path,
    sniff_asset_type,
};

#[test]
fn compare_versions_compares_numbers_not_strings() {
    assert_eq!(compare_versions("8.10.0", "8.6.0"), Ordering::Greater);
    assert_eq!(compare_versions("1.0.0", "1.0.1"), Ordering::Less);
    assert_eq!(compare_versions("2.3.4", "2.3.4"), Ordering::Equal);
    assert_eq!(compare_versions("10.0.0", "9.99.99"), Ordering::Greater);
    assert_eq!(compare_versions("1.2.10", "1.2.9"), Ordering::Greater);
    assert_eq!(
        compare_versions("123456789012345678901.0.0", "123456789012345678900.0.0"),
        Ordering::Greater
    );
}

#[test]
fn is_clean_text_rejects_bidi_zero_width_controls_and_padding() {
    assert!(is_clean_text("Midnight", 32));
    assert!(is_clean_text("Глубокий синий", 140));
    assert!(!is_clean_text("abc\u{202e}def", 32));
    assert!(!is_clean_text("abc\u{200b}def", 32));
    assert!(!is_clean_text("a\nb", 32));
    assert!(!is_clean_text("a\u{2028}b", 32));
    assert!(!is_clean_text(" padded", 32));
    assert!(!is_clean_text("", 32));
    assert!(!is_clean_text(&"x".repeat(33), 32));
    assert!(is_clean_text(&"x".repeat(32), 32));
}

#[test]
fn is_theme_path_accepts_only_theme_files() {
    assert!(is_theme_path("theme.css"));
    assert!(is_theme_path("preview.webp"));
    assert!(is_theme_path("preview.png"));
    assert!(is_theme_path("assets/stars.svg"));
    assert!(!is_theme_path("assets/../theme.json"));
    assert!(!is_theme_path("assets/sub/a.png"));
    assert!(!is_theme_path("theme.json"));
    assert!(!is_theme_path("preview.jpg"));
    assert!(!is_theme_path("assets/A.png"));
}

#[test]
fn theme_id_shape() {
    assert!(is_theme_id("midnight"));
    assert!(is_theme_id("a-b"));
    assert!(!is_theme_id("ab"));
    assert!(!is_theme_id("-ab"));
    assert!(!is_theme_id("Midnight"));
    assert!(!is_theme_id("tools"));
}

#[test]
fn sniff_asset_type_reads_magic_bytes() {
    assert_eq!(
        sniff_asset_type(b"\x89PNG\r\n\x1a\n\x00\x00"),
        Some(AssetType::Png)
    );
    assert_eq!(
        sniff_asset_type(&[0xff, 0xd8, 0xff, 0xe0]),
        Some(AssetType::Jpeg)
    );
    assert_eq!(sniff_asset_type(b"GIF89a\x01\x00"), Some(AssetType::Gif));
    assert_eq!(sniff_asset_type(b"GIF87a"), Some(AssetType::Gif));
    assert_eq!(
        sniff_asset_type(b"RIFF\x00\x00\x00\x00WEBPVP8 "),
        Some(AssetType::Webp)
    );
    assert_eq!(
        sniff_asset_type(b"\x00\x00\x00\x1cftypavif"),
        Some(AssetType::Avif)
    );
    assert_eq!(
        sniff_asset_type(b"\x00\x00\x00\x1cftypavis"),
        Some(AssetType::Avif)
    );
    assert_eq!(sniff_asset_type(b"\x00\x00\x00\x1cftypheic"), None);
    assert_eq!(
        sniff_asset_type(b"wOF2\x00\x01\x00\x00"),
        Some(AssetType::Woff2)
    );
    assert_eq!(sniff_asset_type(b"wOFF"), None);
    assert_eq!(
        sniff_asset_type(b"<svg xmlns=\"http://www.w3.org/2000/svg\"/>"),
        Some(AssetType::Svg)
    );
    assert_eq!(
        sniff_asset_type(b"\xef\xbb\xbf\n <?xml version=\"1.0\"?><svg/>"),
        Some(AssetType::Svg)
    );
    assert_eq!(sniff_asset_type(b"<!-- x --><svg/>"), Some(AssetType::Svg));
    assert_eq!(sniff_asset_type(b"<?xml version=\"1.0\"?><html/>"), None);
    assert_eq!(sniff_asset_type(b"hello <svg/>"), None);
    assert_eq!(sniff_asset_type(b"\xff\xfe<\0s\0v\0g\0"), None);
    assert_eq!(sniff_asset_type(b"RIFF"), None);
    assert_eq!(sniff_asset_type(&[]), None);
}

#[test]
fn image_size_reads_every_raster_kind() {
    let png = BASE64
        .decode("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==")
        .unwrap();
    assert_eq!(
        image_size(&png),
        Some(ImageSize {
            width: 1,
            height: 1
        })
    );

    let riff = |chunk: &[u8; 4], body: &[u8]| {
        let mut data = Vec::new();
        data.extend_from_slice(chunk);
        data.extend_from_slice(&(body.len() as u32).to_le_bytes());
        data.extend_from_slice(body);
        let mut head = Vec::new();
        head.extend_from_slice(b"RIFF");
        head.extend_from_slice(&((4 + data.len()) as u32).to_le_bytes());
        head.extend_from_slice(b"WEBP");
        head.extend_from_slice(&data);
        head
    };

    let mut lossy = vec![0, 0, 0, 0x9d, 0x01, 0x2a, 0, 0, 0, 0];
    lossy[6..8].copy_from_slice(&1280u16.to_le_bytes());
    lossy[8..10].copy_from_slice(&800u16.to_le_bytes());
    assert_eq!(
        image_size(&riff(b"VP8 ", &lossy)),
        Some(ImageSize {
            width: 1280,
            height: 800
        })
    );

    let mut lossless = vec![0u8; 5];
    lossless[0] = 0x2f;
    let bits: u32 = 1279 | (799 << 14);
    lossless[1..5].copy_from_slice(&bits.to_le_bytes());
    assert_eq!(
        image_size(&riff(b"VP8L", &lossless)),
        Some(ImageSize {
            width: 1280,
            height: 800
        })
    );

    let mut extended = vec![0u8; 10];
    let w: u32 = 69_999;
    let h: u32 = 999;
    extended[4..7].copy_from_slice(&w.to_le_bytes()[..3]);
    extended[7..10].copy_from_slice(&h.to_le_bytes()[..3]);
    assert_eq!(
        image_size(&riff(b"VP8X", &extended)),
        Some(ImageSize {
            width: 70_000,
            height: 1000
        })
    );

    let mut gif = Vec::new();
    gif.extend_from_slice(b"GIF89a");
    gif.extend_from_slice(&[16, 0, 16, 0, 0x80, 0, 0]);
    gif.extend_from_slice(&[0, 0, 0, 255, 255, 255]);
    gif.extend_from_slice(&[0x21, 0xf9, 4, 0, 0, 0, 0, 0]);
    gif.extend_from_slice(&[0x2c, 0, 0, 0, 0, 0x88, 0x13, 0x10, 0, 0]);
    gif.extend_from_slice(&[2, 2, 0x44, 0x01, 0]);
    gif.push(0x3b);
    assert_eq!(
        image_size(&gif),
        Some(ImageSize {
            width: 5000,
            height: 16
        })
    );

    let mut jpeg = Vec::new();
    jpeg.extend_from_slice(&[0xff, 0xd8, 0xff, 0xe0, 0, 6]);
    jpeg.extend_from_slice(b"JFIF");
    jpeg.extend_from_slice(&[0xff, 0xc2, 0, 11, 8, 0x01, 0x2c, 0x02, 0x58, 1, 1, 0x11, 0]);
    jpeg.extend_from_slice(&[0xff, 0xd9]);
    assert_eq!(
        image_size(&jpeg),
        Some(ImageSize {
            width: 600,
            height: 300
        })
    );

    let make_box = |kind: &[u8; 4], body: &[u8]| {
        let mut out = Vec::new();
        out.extend_from_slice(&((8 + body.len()) as u32).to_be_bytes());
        out.extend_from_slice(kind);
        out.extend_from_slice(body);
        out
    };
    let ispe = |width: u32, height: u32| {
        let mut body = vec![0u8; 12];
        body[4..8].copy_from_slice(&width.to_be_bytes());
        body[8..12].copy_from_slice(&height.to_be_bytes());
        make_box(b"ispe", &body)
    };
    let mut meta_body = ispe(640, 400);
    meta_body.extend_from_slice(&ispe(8000, 200));
    let mut avif = make_box(b"ftyp", b"avif\0\0\0\0mif1");
    avif.extend_from_slice(&make_box(b"meta", &meta_body));
    assert_eq!(
        image_size(&avif),
        Some(ImageSize {
            width: 8000,
            height: 400
        })
    );

    assert_eq!(image_size(b"GIF89a"), None);
    assert_eq!(image_size(&png[..20]), None);
    assert_eq!(
        image_size(&[0xff, 0xd8, 0xff, 0xe0, 0, 2, 0xff, 0xd9]),
        None
    );
    assert_eq!(image_size(&make_box(b"ftyp", b"avif")), None);
    assert_eq!(
        image_size(b"<svg xmlns=\"http://www.w3.org/2000/svg\"/>"),
        None
    );
}
