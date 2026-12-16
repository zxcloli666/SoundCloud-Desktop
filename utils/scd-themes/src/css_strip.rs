use std::collections::BTreeSet;

use crate::css_guard::{
    DYNAMIC_FUNCTIONS, Frame, FrameKind, closer_for, is_image_mime, is_single_string,
    normalize_url_value, open_frame,
};
use crate::css_rewrite::{Cut, StripResult, apply_cuts};
#[cfg(test)]
use crate::css_tokens::tokenize_work;
use crate::css_tokens::{Token, TokenType, tokenize};

const STRIPPED_FUNCTIONS: [&str; 5] = ["image", "src", "element", "-moz-element", "paint"];

pub fn strip_remote_css(css: &str) -> StripResult {
    let scan = tokenize(css);
    let mut steps = 0usize;
    strip_scan(css, &scan.tokens, &mut steps)
}

#[cfg(test)]
pub(crate) fn strip_remote_css_work(css: &str) -> (StripResult, usize) {
    let (scan, mut steps) = tokenize_work(css);
    let result = strip_scan(css, &scan.tokens, &mut steps);
    (result, steps)
}

fn strip_scan(css: &str, tokens: &[Token], steps: &mut usize) -> StripResult {
    let mut cuts = Vec::new();
    let mut bad_image_sets = BTreeSet::new();
    let mut import_end = 0usize;
    let mut has_import_end = false;
    let mut stack: Vec<Frame> = Vec::new();
    let mut next_id = 0usize;

    for (index, token) in tokens.iter().enumerate() {
        *steps += 1;
        if let Some(close) = closer_for(token.kind) {
            let parent_image_set = stack.last().and_then(|top| top.image_set_id);
            let frame = open_frame(token, close, stack.last(), &mut next_id);
            if let Some(top) = stack.last_mut()
                && !top.name.is_empty()
            {
                top.parts.push(token.clone());
            }
            if let Some(pid) = parent_image_set
                && DYNAMIC_FUNCTIONS.contains(&frame.name.as_str())
            {
                bad_image_sets.insert(pid);
            }
            stack.push(frame);
        } else if stack.last().is_some_and(|top| token.kind == top.close) {
            let frame = stack.pop().unwrap();
            maybe_strip_frame(&frame, token.end, &bad_image_sets, &mut cuts);
        } else {
            if let Some(top) = stack.last_mut()
                && !top.name.is_empty()
                && token.kind != TokenType::Whitespace
            {
                top.parts.push(token.clone());
            }
            if token.kind == TokenType::AtKeyword && token.value.eq_ignore_ascii_case("import") {
                if has_import_end && token.start < import_end {
                    continue;
                }
                import_end = find_import_end(tokens, index, css.len(), steps);
                has_import_end = true;
                cuts.push(Cut {
                    start: token.start,
                    end: import_end,
                    text: "/**/".to_owned(),
                });
            } else if token.kind == TokenType::BadUrl
                || (token.kind == TokenType::Url && !is_kept_url(&token.value))
            {
                cuts.push(Cut {
                    start: token.start,
                    end: token.end,
                    text: "none".to_owned(),
                });
            } else if token.kind == TokenType::String
                && let Some(top) = stack.last()
                && let Some(is_id) = top.image_set_id
                && top.kind != FrameKind::Url
            {
                let allowed_type = top.kind == FrameKind::Type && is_image_mime(&token.value);
                if !allowed_type && !is_kept_url(&token.value) {
                    bad_image_sets.insert(is_id);
                }
            }
        }
    }

    while let Some(frame) = stack.pop() {
        *steps += 1;
        maybe_strip_frame(&frame, css.len(), &bad_image_sets, &mut cuts);
    }

    apply_cuts(css, cuts)
}

fn find_import_end(tokens: &[Token], index: usize, css_len: usize, steps: &mut usize) -> usize {
    let mut expected = Vec::new();
    for next in &tokens[index + 1..] {
        *steps += 1;
        if let Some(close) = closer_for(next.kind) {
            expected.push(close);
        } else if expected.is_empty()
            && matches!(next.kind, TokenType::Semicolon | TokenType::RBrace)
        {
            return if next.kind == TokenType::Semicolon {
                next.end
            } else {
                next.start
            };
        } else if expected.last() == Some(&next.kind) {
            expected.pop();
            if expected.is_empty() && next.kind == TokenType::RBrace {
                return next.end;
            }
        }
    }
    css_len
}

fn maybe_strip_frame(
    frame: &Frame,
    end: usize,
    bad_image_sets: &BTreeSet<usize>,
    cuts: &mut Vec<Cut>,
) {
    let kept = is_single_string(&frame.parts) && is_kept_url(&frame.parts[0].value);
    let removed = (frame.kind == FrameKind::Url && !kept)
        || STRIPPED_FUNCTIONS.contains(&frame.name.as_str())
        || bad_image_sets.contains(&frame.id);
    if removed {
        cuts.push(Cut {
            start: frame.open.start,
            end,
            text: "none".to_owned(),
        });
    }
}

fn is_kept_url(raw: &str) -> bool {
    let value = normalize_url_value(raw);
    if value.is_empty() {
        return true;
    }
    let lower = value.to_ascii_lowercase();
    if lower.starts_with("data:")
        || lower.starts_with("blob:")
        || lower.starts_with("asset:")
        || lower.starts_with("http://asset.localhost/")
        || lower.starts_with("https://asset.localhost/")
    {
        return true;
    }
    if let Some(rest) = value.strip_prefix('#') {
        return rest
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-');
    }
    !value.starts_with("//")
        && value.bytes().all(|b| {
            b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'~' | b'%' | b'/' | b'-')
        })
}
