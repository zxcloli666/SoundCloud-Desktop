use std::collections::BTreeSet;

use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;

use crate::rules::{ASSET_MAX_SIDE, image_size};

pub fn first_control(text: &str) -> Option<usize> {
    for (idx, b) in text.bytes().enumerate() {
        if b <= 8 || b == 11 || (14..=31).contains(&b) || b == 127 {
            return Some(idx);
        }
    }
    None
}

pub fn raster_problem(body: &str, base64: bool) -> Option<String> {
    let bytes = if base64 {
        let Some(bytes) = decode_base64_loose(body) else {
            return Some("image cannot be decoded".to_owned());
        };
        bytes
    } else {
        percent_decode_bytes(body)
    };
    let Some(size) = image_size(&bytes) else {
        return Some("image cannot be read".to_owned());
    };
    if size.width.max(size.height) > ASSET_MAX_SIDE {
        return Some(format!("image is {}x{}, too big", size.width, size.height));
    }
    None
}

pub fn decode_base64_loose(body: &str) -> Option<Vec<u8>> {
    let cleaned: String = body
        .chars()
        .filter(|c| !matches!(c, ' ' | '\t' | '\n' | '\r' | '\x0c'))
        .collect();
    let padded = match cleaned.len() % 4 {
        0 => cleaned,
        2 => format!("{cleaned}=="),
        3 => format!("{cleaned}="),
        _ => return None,
    };
    BASE64.decode(padded.as_bytes()).ok()
}

pub fn percent_decode_bytes(body: &str) -> Vec<u8> {
    let bytes = body.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let (Some(hi), Some(lo)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2]))
        {
            out.push((hi << 4) | lo);
            i += 3;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    out
}

pub(crate) fn scan_svg_entities(text: &str, errors: &mut BTreeSet<String>) {
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'&' {
            let rest = &text[i + 1..];
            let safe = starts_with_ignore_ascii(rest, "amp;")
                || starts_with_ignore_ascii(rest, "lt;")
                || starts_with_ignore_ascii(rest, "gt;")
                || starts_with_ignore_ascii(rest, "quot;")
                || starts_with_ignore_ascii(rest, "apos;");
            if !safe {
                let sample: String = excerpt(text, i).chars().take(8).collect();
                errors.insert(format!("entity {sample}"));
            }
        }
        i += 1;
    }
}

pub(crate) fn scan_svg_raster_data_uris(text: &str, errors: &mut BTreeSet<String>) {
    let lower = text.to_ascii_lowercase();
    let mut pos = 0;
    while let Some(rel) = lower[pos..].find("data:image/") {
        let start = pos + rel;
        let after_prefix = start + "data:image/".len();
        let rest_lower = &lower[after_prefix..];
        let kind_len = ["png", "jpeg", "webp", "gif", "avif"]
            .iter()
            .find(|kind| rest_lower.starts_with(**kind))
            .map(|kind| kind.len());
        let Some(kind_len) = kind_len else {
            pos = after_prefix;
            continue;
        };
        let mut cursor = after_prefix + kind_len;
        let mut is_base64 = false;
        let bytes = lower.as_bytes();
        while cursor < bytes.len() && bytes[cursor] == b';' {
            let param_start = cursor + 1;
            let mut param_end = param_start;
            while param_end < bytes.len() && is_data_param_byte(bytes[param_end]) {
                param_end += 1;
            }
            is_base64 = &lower[param_start..param_end] == "base64";
            cursor = param_end;
        }
        if bytes.get(cursor) != Some(&b',') {
            pos = cursor;
            continue;
        }
        let body_start = cursor + 1;
        let mut body_end = body_start;
        while body_end < text.len()
            && !matches!(text.as_bytes()[body_end], b'"' | b'\'' | b'<' | b'>' | b')')
        {
            body_end += 1;
        }
        let body = &text[body_start..body_end];
        if let Some(problem) = raster_problem(body, is_base64) {
            errors.insert(format!("embedded {problem}"));
        }
        pos = body_end;
    }
}

pub(crate) fn starts_with_ignore_ascii(haystack: &str, needle: &str) -> bool {
    haystack
        .get(..needle.len())
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case(needle))
}

pub(crate) fn excerpt(text: &str, from: usize) -> String {
    let slice = text.get(from..).unwrap_or("");
    slice
        .chars()
        .take(40)
        .take_while(|&c| c != '\r' && c != '\n')
        .collect()
}

fn is_data_param_byte(b: u8) -> bool {
    b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'=' | b'.' | b'_' | b'-')
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}
