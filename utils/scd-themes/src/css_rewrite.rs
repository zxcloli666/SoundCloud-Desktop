use crate::css_guard::{
    Frame, FrameKind, asset_name, closer_for, is_single_string, normalize_url_value, open_frame,
};
pub use crate::css_strip::strip_remote_css;
use crate::css_tokens::{TokenType, tokenize};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StripResult {
    pub css: String,
    pub blocked: u32,
}

pub(crate) struct Cut {
    pub start: usize,
    pub end: usize,
    pub text: String,
}

pub fn rewrite_theme_asset_urls(css: &str, resolve: impl Fn(&str) -> String) -> String {
    let scan = tokenize(css);
    let mut cuts = Vec::new();
    let mut stack: Vec<Frame> = Vec::new();
    let mut next_id = 0usize;

    let mut add_rewrite = |raw: &str, start: usize, end: usize| {
        let normalized = normalize_url_value(raw);
        let Some(name) = asset_name(&normalized) else {
            return;
        };
        let target: String = resolve(name)
            .chars()
            .filter(|&c| !matches!(c, '\n' | '\r' | '\x0c'))
            .flat_map(|c| match c {
                '"' => vec!['\\', '"'],
                '\\' => vec!['\\', '\\'],
                other => vec![other],
            })
            .collect();
        cuts.push(Cut {
            start,
            end,
            text: format!("url(\"{target}\")"),
        });
    };

    for token in &scan.tokens {
        if let Some(close) = closer_for(token.kind) {
            let frame = open_frame(token, close, stack.last(), &mut next_id);
            if let Some(top) = stack.last_mut()
                && !top.name.is_empty()
            {
                top.parts.push(token.clone());
            }
            stack.push(frame);
        } else if stack.last().is_some_and(|top| token.kind == top.close) {
            let frame = stack.pop().unwrap();
            if frame.kind == FrameKind::Url && is_single_string(&frame.parts) {
                add_rewrite(&frame.parts[0].value, frame.open.start, token.end);
            }
        } else {
            if let Some(top) = stack.last_mut()
                && !top.name.is_empty()
                && token.kind != TokenType::Whitespace
            {
                top.parts.push(token.clone());
            }
            if token.kind == TokenType::Url {
                add_rewrite(&token.value, token.start, token.end);
            }
        }
    }
    while let Some(frame) = stack.pop() {
        if frame.kind == FrameKind::Url && is_single_string(&frame.parts) {
            add_rewrite(&frame.parts[0].value, frame.open.start, css.len());
        }
    }
    apply_cuts(css, cuts).css
}

pub fn resolve_custom_assets(css: &str, base: &str) -> String {
    let scan = tokenize(css);
    let mut out = String::with_capacity(css.len());
    let mut last = 0usize;
    let mut i = 0usize;
    while i < scan.tokens.len() {
        let token = &scan.tokens[i];
        let mut value = if token.kind == TokenType::Url {
            Some(token.value.as_str())
        } else {
            None
        };
        let mut end = token.end;
        if token.kind == TokenType::Function && token.value.eq_ignore_ascii_case("url") {
            let mut next = i + 1;
            while scan
                .tokens
                .get(next)
                .is_some_and(|t| t.kind == TokenType::Whitespace)
            {
                next += 1;
            }
            let string_tok = scan.tokens.get(next);
            next += 1;
            while scan
                .tokens
                .get(next)
                .is_some_and(|t| t.kind == TokenType::Whitespace)
            {
                next += 1;
            }
            if let Some(st) = string_tok
                && st.kind == TokenType::String
                && scan
                    .tokens
                    .get(next)
                    .is_some_and(|t| t.kind == TokenType::RParen)
            {
                value = Some(st.value.as_str());
                end = scan.tokens[next].end;
                i = next;
            }
        }
        if let Some(raw) = value {
            let norm = normalize_url_value(raw);
            if let Some(name) = custom_asset_name(&norm) {
                out.push_str(&css[last..token.start]);
                out.push_str("url(\"");
                out.push_str(base);
                out.push_str(name);
                out.push_str("\")");
                last = end;
            }
        }
        i += 1;
    }
    out.push_str(&css[last..]);
    out
}

pub(crate) fn apply_cuts(css: &str, mut cuts: Vec<Cut>) -> StripResult {
    cuts.sort_by(|a, b| a.start.cmp(&b.start).then_with(|| b.end.cmp(&a.end)));
    let mut out = String::with_capacity(css.len());
    let mut last = 0usize;
    let mut blocked = 0u32;
    for cut in cuts {
        if cut.start < last {
            continue;
        }
        out.push_str(&css[last..cut.start]);
        out.push_str(&cut.text);
        last = cut.end;
        blocked += 1;
    }
    out.push_str(&css[last..]);
    StripResult { css: out, blocked }
}

fn custom_asset_name(value: &str) -> Option<&str> {
    let lower = value.to_ascii_lowercase();
    let rest_offset = if lower.starts_with("sc-assets/") {
        "sc-assets/".len()
    } else if lower.starts_with("assets/") {
        "assets/".len()
    } else {
        return None;
    };
    let name = &value[rest_offset..];
    let bytes = name.as_bytes();
    if bytes.is_empty() || !bytes[0].is_ascii_alphanumeric() {
        return None;
    }
    bytes[1..]
        .iter()
        .all(|&b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
        .then_some(name)
}
