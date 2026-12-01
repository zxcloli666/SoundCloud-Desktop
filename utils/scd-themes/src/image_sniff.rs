use std::fmt;

use crate::rules::AssetType;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImageSize {
    pub width: u32,
    pub height: u32,
}

impl fmt::Display for ImageSize {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}x{}", self.width, self.height)
    }
}

pub fn sniff_asset_type(bytes: &[u8]) -> Option<AssetType> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Some(AssetType::Png);
    }
    if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
        return Some(AssetType::Jpeg);
    }
    if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        return Some(AssetType::Gif);
    }
    if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return Some(AssetType::Webp);
    }
    if bytes.len() >= 12
        && &bytes[4..8] == b"ftyp"
        && (&bytes[8..12] == b"avif" || &bytes[8..12] == b"avis")
    {
        return Some(AssetType::Avif);
    }
    if bytes.starts_with(b"wOF2") {
        return Some(AssetType::Woff2);
    }
    if looks_like_svg(bytes) {
        return Some(AssetType::Svg);
    }
    None
}

pub fn image_size(bytes: &[u8]) -> Option<ImageSize> {
    let size = match sniff_asset_type(bytes)? {
        AssetType::Png => read_png(bytes)?,
        AssetType::Webp => read_webp(bytes)?,
        AssetType::Gif => read_gif(bytes)?,
        AssetType::Jpeg => read_jpeg(bytes)?,
        AssetType::Avif => read_avif(bytes)?,
        AssetType::Svg | AssetType::Woff2 => return None,
    };
    (size.width > 0 && size.height > 0).then_some(size)
}

fn looks_like_svg(bytes: &[u8]) -> bool {
    let sample = &bytes[..bytes.len().min(1024)];
    let text = match std::str::from_utf8(sample) {
        Ok(text) => text,
        Err(err) if err.error_len().is_none() => {
            std::str::from_utf8(&sample[..err.valid_up_to()]).unwrap_or("")
        }
        Err(_) => return false,
    };
    let rest = text
        .strip_prefix('\u{feff}')
        .unwrap_or(text)
        .trim_start_matches([' ', '\t', '\r', '\n']);
    let valid_start =
        rest.starts_with("<?xml") || rest.starts_with("<svg") || rest.starts_with("<!--");
    valid_start && text.contains("<svg")
}

fn read_png(bytes: &[u8]) -> Option<ImageSize> {
    if bytes.len() < 24 || &bytes[12..16] != b"IHDR" {
        return None;
    }
    Some(ImageSize {
        width: u32::from_be_bytes(bytes[16..20].try_into().ok()?),
        height: u32::from_be_bytes(bytes[20..24].try_into().ok()?),
    })
}

fn read_webp(bytes: &[u8]) -> Option<ImageSize> {
    if bytes.len() >= 30 && &bytes[12..16] == b"VP8 " && &bytes[23..26] == b"\x9d\x01\x2a" {
        let width = u16::from_le_bytes(bytes[26..28].try_into().ok()?) & 0x3fff;
        let height = u16::from_le_bytes(bytes[28..30].try_into().ok()?) & 0x3fff;
        return Some(ImageSize {
            width: u32::from(width),
            height: u32::from(height),
        });
    }
    if bytes.len() >= 25 && &bytes[12..16] == b"VP8L" && bytes[20] == 0x2f {
        let bits = u32::from_le_bytes(bytes[21..25].try_into().ok()?);
        return Some(ImageSize {
            width: (bits & 0x3fff) + 1,
            height: ((bits >> 14) & 0x3fff) + 1,
        });
    }
    if bytes.len() >= 30 && &bytes[12..16] == b"VP8X" {
        let width = u32::from(u16::from_le_bytes(bytes[24..26].try_into().ok()?))
            | (u32::from(bytes[26]) << 16);
        let height = u32::from(u16::from_le_bytes(bytes[27..29].try_into().ok()?))
            | (u32::from(bytes[29]) << 16);
        return Some(ImageSize {
            width: width + 1,
            height: height + 1,
        });
    }
    None
}

fn color_table_bytes(flags: u8) -> usize {
    if flags & 0x80 != 0 {
        3usize << ((flags & 7) + 1)
    } else {
        0
    }
}

fn read_gif(bytes: &[u8]) -> Option<ImageSize> {
    if bytes.len() < 13 {
        return None;
    }
    let mut width = u32::from(u16::from_le_bytes(bytes[6..8].try_into().ok()?));
    let mut height = u32::from(u16::from_le_bytes(bytes[8..10].try_into().ok()?));
    let mut at = 13 + color_table_bytes(bytes[10]);
    while at < bytes.len() && bytes[at] != 0x3b {
        if bytes[at] == 0x2c {
            if at + 10 >= bytes.len() {
                return None;
            }
            let x = u32::from(u16::from_le_bytes(bytes[at + 1..at + 3].try_into().ok()?));
            let y = u32::from(u16::from_le_bytes(bytes[at + 3..at + 5].try_into().ok()?));
            let w = u32::from(u16::from_le_bytes(bytes[at + 5..at + 7].try_into().ok()?));
            let h = u32::from(u16::from_le_bytes(bytes[at + 7..at + 9].try_into().ok()?));
            width = width.max(x + w);
            height = height.max(y + h);
            at += 11 + color_table_bytes(bytes[at + 9]);
        } else if bytes[at] == 0x21 {
            at += 2;
        } else {
            return None;
        }
        while at < bytes.len() && bytes[at] != 0 {
            at += usize::from(bytes[at]) + 1;
        }
        at += 1;
    }
    Some(ImageSize { width, height })
}

fn read_jpeg(bytes: &[u8]) -> Option<ImageSize> {
    let mut at = 2usize;
    while at + 9 <= bytes.len() {
        if bytes[at] != 0xff {
            return None;
        }
        let marker = bytes[at + 1];
        if marker == 0xff {
            at += 1;
        } else if (0xc0..=0xcf).contains(&marker) && !matches!(marker, 0xc4 | 0xc8 | 0xcc) {
            let height = u32::from(u16::from_be_bytes(bytes[at + 5..at + 7].try_into().ok()?));
            let width = u32::from(u16::from_be_bytes(bytes[at + 7..at + 9].try_into().ok()?));
            return Some(ImageSize { width, height });
        } else if marker == 0x01 || (0xd0..=0xd8).contains(&marker) {
            at += 2;
        } else {
            let len = usize::from(u16::from_be_bytes(bytes[at + 2..at + 4].try_into().ok()?));
            at += 2 + len;
        }
    }
    None
}

fn read_avif(bytes: &[u8]) -> Option<ImageSize> {
    let mut width = 0u32;
    let mut height = 0u32;
    let mut at = 8usize;
    while at + 16 <= bytes.len() {
        if &bytes[at..at + 4] == b"ispe" {
            width = width.max(u32::from_be_bytes(bytes[at + 8..at + 12].try_into().ok()?));
            height = height.max(u32::from_be_bytes(bytes[at + 12..at + 16].try_into().ok()?));
        }
        at += 1;
    }
    Some(ImageSize { width, height })
}
