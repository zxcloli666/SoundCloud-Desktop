use std::fs;
use std::io::Read;
use std::path::Path;

use percent_encoding::{AsciiSet, CONTROLS, utf8_percent_encode};
use sc_net::sniff_content_type;

use crate::error::WallpaperError;

pub const MEDIA_ROUTE: &str = "wallpapers";
pub const DESKTOP_PREFIX: &str = "desktop_";
pub const MAX_WALLPAPER_BYTES: usize = 50 * 1024 * 1024;

pub const WALLPAPER_EXTENSIONS: [&str; 13] = [
    "jpg", "jpeg", "jfif", "png", "webp", "gif", "avif", "bmp", "svg", "heic", "jxl", "tif", "tiff",
];

const PATH_ENCODE: &AsciiSet = &CONTROLS
    .add(b' ')
    .add(b'"')
    .add(b'#')
    .add(b'%')
    .add(b'/')
    .add(b'<')
    .add(b'>')
    .add(b'?')
    .add(b'\\')
    .add(b'`')
    .add(b'{')
    .add(b'}');

pub fn is_desktop_wallpaper(name: &str) -> bool {
    name.starts_with(DESKTOP_PREFIX)
}

pub fn media_url(name: &str) -> String {
    format!(
        "/m/{MEDIA_ROUTE}/{}",
        utf8_percent_encode(name, PATH_ENCODE)
    )
}

pub fn shown_ext(source: &Path, formats: &[&str]) -> Option<String> {
    let ext = source
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("jpg")
        .to_ascii_lowercase();
    formats.contains(&ext.as_str()).then_some(ext)
}

pub fn is_safe_name(name: &str) -> bool {
    !name.is_empty()
        && !name.contains("..")
        && !name.contains('/')
        && !name.contains('\\')
        && !name.contains('\0')
        && !name.ends_with(".part")
}

pub fn is_supported_file(name: &str) -> bool {
    Path::new(name)
        .extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| WALLPAPER_EXTENSIONS.contains(&ext.to_ascii_lowercase().as_str()))
}

pub(crate) fn local_extension(source: &Path) -> Result<&'static str, WallpaperError> {
    if let Some(ext) = source.extension().and_then(|ext| ext.to_str()) {
        let lower = ext.to_ascii_lowercase();
        if let Some(&known) = WALLPAPER_EXTENSIONS.iter().find(|&&item| item == lower) {
            return Ok(known);
        }
    }
    let head = read_head(source)?;
    extension_from_sniff(sniff_content_type(&head)).ok_or(WallpaperError::UnsupportedFormat)
}

fn read_head(source: &Path) -> Result<Vec<u8>, WallpaperError> {
    let mut file = fs::File::open(source).map_err(|error| WallpaperError::Io(error.to_string()))?;
    let mut buf = vec![0u8; 32];
    let n = file
        .read(&mut buf)
        .map_err(|error| WallpaperError::Io(error.to_string()))?;
    buf.truncate(n);
    Ok(buf)
}

pub(crate) fn downloaded_extension(
    bytes: &[u8],
    source_url: &str,
) -> Result<&'static str, WallpaperError> {
    if let Some(ext) = extension_from_sniff(sniff_content_type(bytes)) {
        return Ok(ext);
    }
    if bytes.len() >= 2 && &bytes[..2] == b"BM" {
        return Ok("bmp");
    }
    if bytes.len() >= 4
        && (bytes[..4] == [0x49, 0x49, 0x2A, 0x00] || bytes[..4] == [0x4D, 0x4D, 0x00, 0x2A])
    {
        return Ok("tiff");
    }
    if bytes.len() >= 12
        && &bytes[4..8] == b"ftyp"
        && matches!(&bytes[8..12], b"heic" | b"heix" | b"mif1" | b"msf1")
    {
        return Ok("heic");
    }
    if bytes.len() >= 12
        && (bytes[..2] == [0xFF, 0x0A]
            || bytes[..12]
                == [
                    0x00, 0x00, 0x00, 0x0C, 0x4A, 0x58, 0x4C, 0x20, 0x0D, 0x0A, 0x87, 0x0A,
                ])
    {
        return Ok("jxl");
    }
    if looks_like_markup(bytes) {
        return Err(WallpaperError::UnsupportedFormat);
    }
    if let Ok(parsed) = url::Url::parse(source_url)
        && let Some(ext) = Path::new(parsed.path())
            .extension()
            .and_then(|e| e.to_str())
    {
        let lower = ext.to_ascii_lowercase();
        if let Some(&known) = WALLPAPER_EXTENSIONS
            .iter()
            .find(|&&item| item == lower && item != "svg")
        {
            return Ok(known);
        }
    }
    Err(WallpaperError::UnsupportedFormat)
}

fn looks_like_markup(bytes: &[u8]) -> bool {
    let trimmed = bytes
        .iter()
        .skip_while(|b| b.is_ascii_whitespace())
        .take(16)
        .copied()
        .collect::<Vec<_>>();
    let lower = String::from_utf8_lossy(&trimmed).to_ascii_lowercase();
    lower.starts_with("<!doctype") || lower.starts_with("<html") || lower.starts_with('{')
}

fn extension_from_sniff(mime: &str) -> Option<&'static str> {
    match mime {
        "image/jpeg" => Some("jpg"),
        "image/png" => Some("png"),
        "image/webp" => Some("webp"),
        "image/gif" => Some("gif"),
        "image/avif" => Some("avif"),
        "image/svg+xml" => Some("svg"),
        _ => None,
    }
}

pub(crate) fn content_type_for(filename: &str, bytes: &[u8]) -> &'static str {
    let ext = Path::new(filename)
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase);
    match ext.as_deref() {
        Some("png") => "image/png",
        Some("webp") => "image/webp",
        Some("gif") => "image/gif",
        Some("avif") => "image/avif",
        Some("svg") => "image/svg+xml",
        Some("heic") => "image/heic",
        Some("jxl") => "image/jxl",
        Some("bmp") => "image/bmp",
        Some("tif" | "tiff") => "image/tiff",
        Some("jpg" | "jpeg" | "jfif") => "image/jpeg",
        _ => sniff_content_type(bytes),
    }
}
