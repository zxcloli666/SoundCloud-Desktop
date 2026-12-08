use std::collections::BTreeMap;

use crate::mini_player::limits::COLOR_ROLES;

#[derive(Debug, Clone, PartialEq)]
pub enum ParsedColor {
    Rgba(u8, u8, u8, u8),
    Role { name: String, alpha: Option<f32> },
    PaletteKey { name: String, alpha: Option<f32> },
}

pub const PALETTE_KEY_PATTERN: &str = r"^[a-z][a-z0-9_-]{0,31}$";

pub const COLOR_SPEC_PATTERN: &str = r"^(?:#(?:[0-9a-fA-F]{6}|[0-9a-fA-F]{8})|transparent|(?:accent|accent-hi|accent-contrast|cover|cover-muted|background|surface|text|text-muted|border|ink|paper|shade|ok|warn|bad|palette\.[a-z][a-z0-9_-]{0,31})(?:@(?:0(?:\.\d+)?|1(?:\.0+)?))?)$";

pub fn is_palette_key(name: &str) -> bool {
    let bytes = name.as_bytes();
    if bytes.is_empty() || bytes.len() > 32 {
        return false;
    }
    bytes[0].is_ascii_lowercase()
        && bytes[1..]
            .iter()
            .all(|&b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
}

pub fn parse_hex_rgba(raw: &str) -> Option<(u8, u8, u8, u8)> {
    let hex = raw.strip_prefix('#')?;
    if !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    match hex.len() {
        6 => Some((
            u8::from_str_radix(&hex[0..2], 16).ok()?,
            u8::from_str_radix(&hex[2..4], 16).ok()?,
            u8::from_str_radix(&hex[4..6], 16).ok()?,
            255,
        )),
        8 => Some((
            u8::from_str_radix(&hex[0..2], 16).ok()?,
            u8::from_str_radix(&hex[2..4], 16).ok()?,
            u8::from_str_radix(&hex[4..6], 16).ok()?,
            u8::from_str_radix(&hex[6..8], 16).ok()?,
        )),
        _ => None,
    }
}

pub fn parse_color_spec(raw: &str) -> Result<ParsedColor, String> {
    if raw == "transparent" {
        return Ok(ParsedColor::Rgba(0, 0, 0, 0));
    }
    if raw.starts_with('#') {
        let (r, g, b, a) =
            parse_hex_rgba(raw).ok_or_else(|| format!("invalid hex color '{raw}'"))?;
        return Ok(ParsedColor::Rgba(r, g, b, a));
    }
    let (base, alpha) = match raw.split_once('@') {
        Some((left, right)) => {
            let parsed: f32 = right
                .parse()
                .map_err(|_| format!("invalid alpha in color '{raw}'"))?;
            if !parsed.is_finite() || !(0.0..=1.0).contains(&parsed) {
                return Err(format!("color alpha out of 0..=1 in '{raw}'"));
            }
            (left, Some(parsed))
        }
        None => (raw, None),
    };
    if let Some(key) = base.strip_prefix("palette.") {
        if !is_palette_key(key) {
            return Err(format!("invalid palette key in '{raw}'"));
        }
        return Ok(ParsedColor::PaletteKey {
            name: key.to_owned(),
            alpha,
        });
    }
    if COLOR_ROLES.contains(&base) {
        return Ok(ParsedColor::Role {
            name: base.to_owned(),
            alpha,
        });
    }
    Err(format!("unknown color '{raw}'"))
}

pub fn validate_color_spec(
    raw: &str,
    palette: &BTreeMap<String, String>,
    where_at: &str,
    errors: &mut Vec<String>,
) {
    match parse_color_spec(raw) {
        Ok(ParsedColor::PaletteKey { name, .. }) => {
            if !palette.contains_key(&name) {
                errors.push(format!("{where_at}: unknown palette color '{name}'"));
            }
        }
        Ok(_) => {}
        Err(reason) => errors.push(format!("{where_at}: {reason}")),
    }
}
