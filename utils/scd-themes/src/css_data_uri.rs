use std::collections::BTreeSet;

use crate::css_guard::{GuardCode, GuardIssue, asset_name, normalize_url_value, push_issue};
use crate::css_tokens::Position;
use crate::rules::DATA_URI_MAX_CHARS;
use crate::svg_guard::{decode_base64_loose, inspect_svg, raster_problem};

pub(crate) fn check_url(
    raw: &str,
    at: Position,
    asset_names: &[&str],
    assets: &mut BTreeSet<String>,
    errors: &mut Vec<GuardIssue>,
    warnings: &mut Vec<GuardIssue>,
) {
    let value = normalize_url_value(raw);
    if value.len() >= 5 && value[..5].eq_ignore_ascii_case("data:") {
        check_data_uri(&value, at, errors, warnings);
        return;
    }
    if value.bytes().any(|b| b <= b' ' || b == 0x7f || b == b'\\') {
        push_issue(
            errors,
            GuardCode::Url,
            at,
            "url has a space, control or backslash",
        );
        return;
    }
    if let Some(name) = asset_name(&value) {
        assets.insert(name.to_owned());
        if !asset_names.contains(&name) {
            push_issue(
                errors,
                GuardCode::AssetMissing,
                at,
                format!("no file assets/{name}"),
            );
        }
    } else if !is_fragment(&value) {
        push_issue(
            errors,
            GuardCode::Url,
            at,
            "url must be assets/<file>, #id or data:",
        );
    }
}

fn check_data_uri(
    value: &str,
    at: Position,
    errors: &mut Vec<GuardIssue>,
    warnings: &mut Vec<GuardIssue>,
) {
    let Some((mime, base64, body_start)) = parse_data_uri_head(value) else {
        push_issue(
            errors,
            GuardCode::DataUri,
            at,
            "data: must be an image or woff2",
        );
        return;
    };
    if value.encode_utf16().count() > DATA_URI_MAX_CHARS {
        push_issue(errors, GuardCode::DataUri, at, "data: is too long");
        return;
    }
    if mime == "font/woff2" {
        return;
    }
    let body = &value[body_start..];
    if mime != "image/svg+xml" {
        if let Some(problem) = raster_problem(body, base64) {
            push_issue(errors, GuardCode::DataUri, at, format!("data: {problem}"));
        }
        return;
    }
    let svg = if base64 {
        let Some(bytes) = decode_base64_loose(body) else {
            push_issue(
                errors,
                GuardCode::DataUri,
                at,
                "data: svg cannot be decoded",
            );
            return;
        };
        bytes.into_iter().map(char::from).collect::<String>()
    } else {
        match percent_encoding::percent_decode_str(body).decode_utf8() {
            Ok(decoded) => decoded.into_owned(),
            Err(_) => {
                push_issue(
                    errors,
                    GuardCode::DataUri,
                    at,
                    "data: svg cannot be decoded",
                );
                return;
            }
        }
    };
    let result = inspect_svg(&svg);
    if let Some(first) = result.errors.first() {
        push_issue(
            errors,
            GuardCode::DataUri,
            at,
            format!("data: svg: {first}"),
        );
    }
    if !result.warnings.is_empty() {
        push_issue(warnings, GuardCode::SvgText, at, "data: svg has text");
    }
}

fn parse_data_uri_head(value: &str) -> Option<(&'static str, bool, usize)> {
    let lower = value.to_ascii_lowercase();
    let rest = lower.strip_prefix("data:")?;
    let mimes = [
        "image/svg+xml",
        "image/png",
        "image/jpeg",
        "image/webp",
        "image/gif",
        "image/avif",
        "font/woff2",
    ];
    let mime = *mimes.iter().find(|m| rest.starts_with(**m))?;
    let mut cursor = "data:".len() + mime.len();
    let bytes = lower.as_bytes();
    let mut base64 = false;
    while bytes.get(cursor) == Some(&b';') {
        let start = cursor + 1;
        let mut end = start;
        while end < bytes.len()
            && (bytes[end].is_ascii_lowercase()
                || bytes[end].is_ascii_digit()
                || matches!(bytes[end], b'=' | b'.' | b'_' | b'-'))
        {
            end += 1;
        }
        if end == start {
            return None;
        }
        base64 = &lower[start..end] == "base64";
        cursor = end;
    }
    if bytes.get(cursor) != Some(&b',') {
        return None;
    }
    Some((mime, base64, cursor + 1))
}

fn is_fragment(value: &str) -> bool {
    let Some(rest) = value.strip_prefix('#') else {
        return false;
    };
    !rest.is_empty()
        && rest
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}
