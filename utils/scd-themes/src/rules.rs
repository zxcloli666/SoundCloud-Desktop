use std::cmp::Ordering;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub use crate::image_sniff::{ImageSize, image_size, sniff_asset_type};
use crate::mini_player::limits::{
    MINI_PLAYER_FILE_NAME, MINI_PREVIEW_GAME_NAME, MINI_PREVIEW_NORMAL_NAME,
};
pub use crate::rules_json::rules_json;

pub const CSS_MAX_BYTES: usize = 262_144;
pub const DATA_URI_MAX_CHARS: usize = 65_536;
pub const ASSET_MAX_BYTES: usize = 1_048_576;
pub const ASSETS_TOTAL_MAX_BYTES: usize = 3_145_728;
pub const ASSETS_MAX_COUNT: usize = 24;
pub const ASSET_MAX_SIDE: u32 = 4096;
pub const PREVIEW_MAX_BYTES: usize = 262_144;
pub const PREVIEW_MIN_WIDTH: u32 = 960;
pub const PREVIEW_MAX_WIDTH: u32 = 1600;
pub const PREVIEW_MIN_ASPECT: f64 = 1.4;
pub const PREVIEW_MAX_ASPECT: f64 = 1.8;
pub const INDEX_MAX_BYTES: usize = 2_097_152;

pub const NAME_MAX_CHARS: usize = 32;
pub const DESCRIPTION_MAX_CHARS: usize = 140;
pub const AUTHOR_NAME_MAX_CHARS: usize = 40;

pub const THEME_ID_PATTERN: &str = r"^[a-z0-9][a-z0-9-]{1,30}[a-z0-9]$";
pub const THEME_ASSET_NAME_PATTERN: &str =
    r"^[a-z0-9][a-z0-9_-]{0,47}\.(webp|png|jpg|jpeg|avif|gif|svg|woff2)$";
pub const SHA256_PATTERN: &str = r"^[0-9a-f]{64}$";
pub const GIT_REV_PATTERN: &str = r"^[0-9a-f]{40}$";
pub const SEMVER_PATTERN: &str = r"^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$";
pub const HEX_COLOR_PATTERN: &str = r"^#[0-9a-f]{6}$";
pub const GITHUB_LOGIN_PATTERN: &str = r"^[A-Za-z0-9](?:[A-Za-z0-9-]{0,37}[A-Za-z0-9])?$";

pub const THEME_RESERVED_IDS: &[&str] = &["tools"];
pub const THEME_PREVIEW_PATHS: &[&str] = &["preview.webp", "preview.png"];
pub const THEME_LICENSES: &[&str] = &["MIT", "Apache-2.0", "CC0-1.0", "CC-BY-4.0", "CC-BY-SA-4.0"];
pub const THEME_LANGS: &[&str] = &[
    "en", "ru", "tr", "ko", "pt", "es", "fr", "uk", "de", "ar", "zh",
];
pub const THEME_FONTS: &[&str] = &[
    "inter",
    "manrope",
    "onest",
    "golos",
    "montserrat",
    "rubik",
    "nunito",
    "raleway",
    "comfortaa",
    "system",
];
pub const THEME_SCHEMES: &[&str] = &["dark", "white"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum ThemeScheme {
    Dark,
    White,
}

impl ThemeScheme {
    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "dark" => Some(Self::Dark),
            "white" => Some(Self::White),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetType {
    Webp,
    Png,
    Jpeg,
    Avif,
    Gif,
    Svg,
    Woff2,
}

impl AssetType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Webp => "webp",
            Self::Png => "png",
            Self::Jpeg => "jpeg",
            Self::Avif => "avif",
            Self::Gif => "gif",
            Self::Svg => "svg",
            Self::Woff2 => "woff2",
        }
    }

    pub fn from_ext(ext: &str) -> Option<Self> {
        match ext {
            "webp" => Some(Self::Webp),
            "png" => Some(Self::Png),
            "jpg" | "jpeg" => Some(Self::Jpeg),
            "avif" => Some(Self::Avif),
            "gif" => Some(Self::Gif),
            "svg" => Some(Self::Svg),
            "woff2" => Some(Self::Woff2),
            _ => None,
        }
    }
}

pub fn is_theme_id(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() < 3 || bytes.len() > 32 || THEME_RESERVED_IDS.contains(&value) {
        return false;
    }
    is_lower_alnum(bytes[0])
        && is_lower_alnum(bytes[bytes.len() - 1])
        && bytes[1..bytes.len() - 1]
            .iter()
            .all(|&b| is_lower_alnum(b) || b == b'-')
}

pub fn is_theme_asset_name(name: &str) -> bool {
    let Some((stem, ext)) = name.rsplit_once('.') else {
        return false;
    };
    if !matches!(
        ext,
        "webp" | "png" | "jpg" | "jpeg" | "avif" | "gif" | "svg" | "woff2"
    ) {
        return false;
    }
    let bytes = stem.as_bytes();
    if bytes.is_empty() || bytes.len() > 48 {
        return false;
    }
    is_lower_alnum(bytes[0])
        && bytes[1..]
            .iter()
            .all(|&b| is_lower_alnum(b) || b == b'_' || b == b'-')
}

pub fn is_theme_path(path: &str) -> bool {
    if path == "theme.css"
        || path == MINI_PLAYER_FILE_NAME
        || path == MINI_PREVIEW_NORMAL_NAME
        || path == MINI_PREVIEW_GAME_NAME
        || THEME_PREVIEW_PATHS.contains(&path)
    {
        return true;
    }
    path.strip_prefix("assets/")
        .is_some_and(is_theme_asset_name)
}

pub fn is_sha256(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(is_lower_hex)
}

pub fn is_git_rev(value: &str) -> bool {
    value.len() == 40 && value.bytes().all(is_lower_hex)
}

pub fn is_semver(value: &str) -> bool {
    let mut parts = value.split('.');
    let Some(a) = parts.next() else { return false };
    let Some(b) = parts.next() else { return false };
    let Some(c) = parts.next() else { return false };
    parts.next().is_none() && is_semver_part(a) && is_semver_part(b) && is_semver_part(c)
}

pub fn is_hex_color(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 7 && bytes[0] == b'#' && bytes[1..].iter().copied().all(is_lower_hex)
}

pub fn is_github_login(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.is_empty() || bytes.len() > 39 {
        return false;
    }
    if bytes.len() == 1 {
        return bytes[0].is_ascii_alphanumeric();
    }
    bytes[0].is_ascii_alphanumeric()
        && bytes[bytes.len() - 1].is_ascii_alphanumeric()
        && bytes[1..bytes.len() - 1]
            .iter()
            .all(|&b| b.is_ascii_alphanumeric() || b == b'-')
}

pub fn is_clean_text(text: &str, max_len: usize) -> bool {
    let utf16_len = text.encode_utf16().count();
    if utf16_len == 0 || utf16_len > max_len {
        return false;
    }
    text == text.trim() && !text.chars().any(is_unsafe_text_char)
}

pub fn compare_versions(a: &str, b: &str) -> Ordering {
    let left: Vec<&str> = a.split('.').collect();
    let right: Vec<&str> = b.split('.').collect();
    for i in 0..3 {
        let x = left.get(i).copied().unwrap_or("");
        let y = right.get(i).copied().unwrap_or("");
        match x.len().cmp(&y.len()) {
            Ordering::Equal => match x.cmp(y) {
                Ordering::Equal => continue,
                ord => return ord,
            },
            ord => return ord,
        }
    }
    Ordering::Equal
}

fn is_lower_alnum(b: u8) -> bool {
    b.is_ascii_lowercase() || b.is_ascii_digit()
}

fn is_lower_hex(b: u8) -> bool {
    b.is_ascii_digit() || (b'a'..=b'f').contains(&b)
}

fn is_semver_part(part: &str) -> bool {
    if part == "0" {
        return true;
    }
    let bytes = part.as_bytes();
    !bytes.is_empty() && bytes[0] != b'0' && bytes.iter().all(|b| b.is_ascii_digit())
}

fn is_unsafe_text_char(c: char) -> bool {
    let code = c as u32;
    c.is_control()
        || matches!(
            code,
            0x00ad
                | 0x0600..=0x0605
                | 0x061c
                | 0x06dd
                | 0x070f
                | 0x0890..=0x0891
                | 0x08e2
                | 0x180e
                | 0x200b..=0x200f
                | 0x2028..=0x202e
                | 0x2060..=0x2064
                | 0x2066..=0x206f
                | 0xfeff
                | 0xfff9..=0xfffb
                | 0x110bd
                | 0x110cd
                | 0x13430..=0x1343f
                | 0x1bca0..=0x1bca3
                | 0x1d173..=0x1d17a
                | 0xe0001
                | 0xe0020..=0xe007f
        )
}
