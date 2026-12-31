use chrono::{DateTime, Utc};
use serde::Serialize;
use serde_json::json;
use ts_rs::TS;

const IMAGES_UPSTREAMS: [&str; 2] = [
    "https://images.scnative.dev",
    "https://images.scnative.space",
];

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum RichTextPart {
    Text { text: String },
    Link { text: String, href: String },
    Mention { text: String },
    Time { text: String, seconds: f64 },
}

pub fn parse_rich_text(text: &str, max_seconds: f64) -> Vec<RichTextPart> {
    let bytes = text.as_bytes();
    let len = bytes.len();
    let mut parts = Vec::new();
    let mut cursor = 0usize;
    let mut i = 0usize;
    let mut has_special = false;

    while i < len {
        if let Some((end, part)) = match_token(text, bytes, i, max_seconds) {
            has_special = true;
            if i > cursor {
                parts.push(RichTextPart::Text {
                    text: text[cursor..i].to_owned(),
                });
            }
            parts.push(part);
            i = end;
            cursor = end;
            continue;
        }
        i += text[i..].chars().next().map_or(1, char::len_utf8);
    }

    if !has_special {
        return Vec::new();
    }
    if cursor < len {
        parts.push(RichTextPart::Text {
            text: text[cursor..].to_owned(),
        });
    }
    parts
}

fn match_token(
    text: &str,
    bytes: &[u8],
    i: usize,
    max_seconds: f64,
) -> Option<(usize, RichTextPart)> {
    let rest = &text[i..];
    if rest.starts_with("http://") || rest.starts_with("https://") {
        let mut end = i;
        for ch in rest.chars() {
            if ch.is_whitespace() || matches!(ch, '<' | '>' | '"' | '\'' | ')') {
                break;
            }
            end += ch.len_utf8();
        }
        let href = text[i..end].to_owned();
        return Some((
            end,
            RichTextPart::Link {
                text: href.clone(),
                href,
            },
        ));
    }

    if bytes[i] == b'@' {
        let mut end = i + 1;
        while end < bytes.len()
            && (bytes[end].is_ascii_alphanumeric() || matches!(bytes[end], b'_' | b'.' | b'-'))
        {
            end += 1;
        }
        let name_len = end - (i + 1);
        if (2..=32).contains(&name_len) {
            return Some((
                end,
                RichTextPart::Mention {
                    text: text[i..end].to_owned(),
                },
            ));
        }
    }

    if bytes[i].is_ascii_digit()
        && (i == 0 || !is_word_byte(bytes[i - 1]))
        && let Some((end, sec)) = match_timecode(text, bytes, i)
        && (end == bytes.len() || !is_word_byte(bytes[end]))
        && (max_seconds <= 0.0 || sec <= max_seconds)
    {
        return Some((
            end,
            RichTextPart::Time {
                text: text[i..end].to_owned(),
                seconds: sec,
            },
        ));
    }

    None
}

fn is_word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn match_timecode(text: &str, bytes: &[u8], start: usize) -> Option<(usize, f64)> {
    let mut end = start;
    while end < bytes.len() && (bytes[end].is_ascii_digit() || bytes[end] == b':') {
        end += 1;
    }
    let slice = &text[start..end];
    let mut segs = slice.split(':');
    let a = segs.next()?;
    let b = segs.next()?;
    let c = segs.next();
    if segs.next().is_some() {
        return None;
    }
    match c {
        None => {
            if !(1..=2).contains(&a.len()) || b.len() != 2 {
                return None;
            }
            let m: u32 = a.parse().ok()?;
            let s: u32 = b.parse().ok()?;
            (s < 60).then_some((end, f64::from(m * 60 + s)))
        }
        Some(c) => {
            if !(1..=2).contains(&a.len()) || !(1..=2).contains(&b.len()) || c.len() != 2 {
                return None;
            }
            let h: u32 = a.parse().ok()?;
            let m: u32 = b.parse().ok()?;
            let s: u32 = c.parse().ok()?;
            (m < 60 && s < 60).then_some((end, f64::from(h * 3600 + m * 60 + s)))
        }
    }
}

pub fn format_relative_age(iso: &str, now_secs: i64) -> Option<String> {
    let parsed = DateTime::parse_from_rfc3339(iso).ok()?.timestamp();
    let diff = (now_secs - parsed).max(0);
    if diff < 3600 {
        Some(format!("{}m", (diff / 60).max(1)))
    } else if diff < 86_400 {
        Some(format!("{}h", diff / 3600))
    } else {
        Some(format!("{}d", diff / 86_400))
    }
}

pub fn now_unix_secs() -> i64 {
    Utc::now().timestamp()
}

pub fn format_timestamp_ms(ms: u32) -> String {
    let total = ms / 1000;
    let (h, m, s) = (total / 3600, (total % 3600) / 60, total % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

pub fn initials_of(name: &str) -> String {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return "?".to_owned();
    }
    let mut words = trimmed.split_whitespace();
    if let (Some(a), Some(b)) = (words.next(), words.next())
        && let (Some(ca), Some(cb)) = (a.chars().next(), b.chars().next())
    {
        return format!("{ca}{cb}").to_uppercase();
    }
    trimmed.chars().take(2).collect::<String>().to_uppercase()
}

pub fn proxy_image_url(raw: Option<&str>, size: &str) -> Option<String> {
    let trimmed = raw?.trim();
    if trimmed.is_empty() {
        return None;
    }
    if trimmed.starts_with("/m/") || trimmed.starts_with("data:") || trimmed.starts_with("blob:") {
        return Some(trimmed.to_owned());
    }
    let sized = replace_large_suffix(trimmed, size);
    let mut payload = Vec::with_capacity(IMAGES_UPSTREAMS.len() + 1);
    payload.push(json!(sized));
    payload.extend(IMAGES_UPSTREAMS.iter().map(|upstream| json!(upstream)));
    let payload = serde_json::to_string(&payload).ok()?;
    let b64 = encode_base64_uri(payload.as_bytes());
    Some(format!("/m/img/{b64}"))
}

fn replace_large_suffix(url: &str, size: &str) -> String {
    let (base, query) = url.split_once('?').map_or((url, ""), |(b, q)| (b, q));
    let lower = base.to_ascii_lowercase();
    for ext in [".jpg", ".jpeg", ".png", ".webp"] {
        let needle = format!("-large{ext}");
        if lower.ends_with(&needle) {
            let cut = base.len() - needle.len();
            let orig_ext = &base[base.len() - ext.len()..];
            return if query.is_empty() {
                format!("{}-{size}{orig_ext}", &base[..cut])
            } else {
                format!("{}-{size}{orig_ext}?{query}", &base[..cut])
            };
        }
    }
    url.to_owned()
}

fn encode_base64_uri(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    let push = |out: &mut String, b: u8| match b {
        b'+' => out.push_str("%2B"),
        b'/' => out.push_str("%2F"),
        b'=' => out.push_str("%3D"),
        c => out.push(c as char),
    };
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0];
        let b1 = *chunk.get(1).unwrap_or(&0);
        let b2 = *chunk.get(2).unwrap_or(&0);
        push(&mut out, TABLE[(b0 >> 2) as usize]);
        push(&mut out, TABLE[(((b0 & 0x03) << 4) | (b1 >> 4)) as usize]);
        if chunk.len() > 1 {
            push(&mut out, TABLE[(((b1 & 0x0f) << 2) | (b2 >> 6)) as usize]);
        } else {
            push(&mut out, b'=');
        }
        if chunk.len() > 2 {
            push(&mut out, TABLE[(b2 & 0x3f) as usize]);
        } else {
            push(&mut out, b'=');
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_rich_tokens_and_formats_row_fields() {
        let parts = parse_rich_text("Intro 0:32 @kavinsky https://sc.dev/a 9:59", 258.0);
        assert_eq!(parts.len(), 7);
        assert_eq!(
            parts[1],
            RichTextPart::Time {
                text: "0:32".into(),
                seconds: 32.0
            }
        );
        assert_eq!(
            parts[3],
            RichTextPart::Mention {
                text: "@kavinsky".into()
            }
        );
        assert_eq!(
            parts[5],
            RichTextPart::Link {
                text: "https://sc.dev/a".into(),
                href: "https://sc.dev/a".into()
            }
        );
        assert!(parse_rich_text("Plain comment text", 258.0).is_empty());
        let utf8 = parse_rich_text("Привет — https://sc.dev/a @lorn", 0.0);
        assert_eq!(utf8.len(), 4);
        assert_eq!(format_timestamp_ms(32_000), "0:32");
        assert_eq!(format_timestamp_ms(3_725_000), "1:02:05");
        assert_eq!(initials_of("Mira Sol"), "MS");
        assert_eq!(initials_of("loli"), "LO");
        assert_eq!(
            format_relative_age("2026-12-01T12:00:00Z", 1_796_299_200),
            Some("2d".into())
        );
        assert!(
            proxy_image_url(Some("https://i1.sndcdn.com/art-large.jpg"), "small")
                .unwrap()
                .starts_with("/m/img/")
        );
    }
}
