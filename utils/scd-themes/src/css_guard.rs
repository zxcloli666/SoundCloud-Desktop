use std::collections::BTreeSet;

pub(crate) use crate::css_guard_checks::{
    Frame, FrameKind, closer_for, is_single_string, open_frame,
};
use crate::css_guard_checks::{check_closed_frame, check_token};
use crate::css_tokens::{Position, TokenType, tokenize};
use crate::rules::{CSS_MAX_BYTES, is_theme_asset_name};
use crate::svg_guard::first_control;

pub(crate) const ALLOWED_AT_RULES: [&str; 10] = [
    "media",
    "supports",
    "keyframes",
    "-webkit-keyframes",
    "font-face",
    "layer",
    "container",
    "property",
    "scope",
    "starting-style",
];
const BANNED_FUNCTIONS: [&str; 7] = [
    "image",
    "src",
    "element",
    "-moz-element",
    "paint",
    "expression",
    "-webkit-canvas",
];
pub(crate) const IMAGE_SET_FUNCTIONS: [&str; 4] = [
    "image-set",
    "-webkit-image-set",
    "cross-fade",
    "-webkit-cross-fade",
];
pub(crate) const DYNAMIC_FUNCTIONS: [&str; 3] = ["var", "env", "attr"];
pub(crate) const BANNED_PROPERTIES: [&str; 4] = [
    "behavior",
    "-moz-binding",
    "app-region",
    "-webkit-app-region",
];
const CONTENT_TEXT_LIMIT: usize = 40;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuardCode {
    Size,
    Control,
    Parse,
    Unbalanced,
    AtRule,
    Url,
    AssetMissing,
    DataUri,
    Function,
    ImageSet,
    Attr,
    Property,
    ContentText,
    SvgText,
}

impl GuardCode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Size => "size",
            Self::Control => "control",
            Self::Parse => "parse",
            Self::Unbalanced => "unbalanced",
            Self::AtRule => "at-rule",
            Self::Url => "url",
            Self::AssetMissing => "asset-missing",
            Self::DataUri => "data-uri",
            Self::Function => "function",
            Self::ImageSet => "image-set",
            Self::Attr => "attr",
            Self::Property => "property",
            Self::ContentText => "content-text",
            Self::SvgText => "svg-text",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuardIssue {
    pub code: GuardCode,
    pub line: usize,
    pub column: usize,
    pub message: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GuardReport {
    pub errors: Vec<GuardIssue>,
    pub warnings: Vec<GuardIssue>,
    pub assets: Vec<String>,
}

pub fn normalize_url_value(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut start = 0;
    let mut end = bytes.len();
    while start < end && bytes[start] <= 0x20 {
        start += 1;
    }
    while end > start && bytes[end - 1] <= 0x20 {
        end -= 1;
    }
    value[start..end]
        .chars()
        .filter(|&c| !matches!(c, '\t' | '\n' | '\r'))
        .collect()
}

pub fn inspect_theme_css(css: &str, asset_names: &[&str]) -> GuardReport {
    let mut errors = Vec::new();
    let mut warnings = Vec::new();
    let mut assets = BTreeSet::new();
    if css.len() > CSS_MAX_BYTES {
        errors.push(GuardIssue {
            code: GuardCode::Size,
            line: 1,
            column: 1,
            message: "theme.css is too big".to_owned(),
        });
        return GuardReport {
            errors,
            warnings,
            assets: Vec::new(),
        };
    }

    let scan = tokenize(css);
    if let Some(control) = first_control(css) {
        push_issue(
            &mut errors,
            GuardCode::Control,
            scan.locate(control),
            "control character",
        );
    }
    for problem in &scan.problems {
        push_issue(
            &mut errors,
            GuardCode::Parse,
            scan.locate(problem.offset),
            problem.message,
        );
    }

    let mut declaration: Option<Position> = None;
    let mut declaration_chars = 0usize;
    let mut stack: Vec<Frame> = Vec::new();
    let mut next_id = 0usize;

    for (index, token) in scan.tokens.iter().enumerate() {
        if let Some(close) = closer_for(token.kind) {
            let frame = open_frame(token, close, stack.last(), &mut next_id);
            if let Some(top) = stack.last_mut()
                && !top.name.is_empty()
            {
                top.parts.push(token.clone());
            }
            if BANNED_FUNCTIONS.contains(&frame.name.as_str()) {
                push_issue(
                    &mut errors,
                    GuardCode::Function,
                    token.position(),
                    format!("{}() is not allowed", frame.name),
                );
            }
            if let Some(parent_is_name) = stack.last().and_then(|top| top.image_set_name.as_deref())
                && DYNAMIC_FUNCTIONS.contains(&frame.name.as_str())
            {
                push_issue(
                    &mut errors,
                    GuardCode::ImageSet,
                    token.position(),
                    format!("{}() inside {parent_is_name}()", frame.name),
                );
            }
            if close == TokenType::RBrace {
                end_declaration(&mut declaration, &mut declaration_chars, &mut warnings);
            }
            stack.push(frame);
        } else if stack.last().is_some_and(|top| token.kind == top.close) {
            let frame = stack.pop().unwrap();
            check_closed_frame(
                &frame,
                true,
                asset_names,
                &mut assets,
                &mut errors,
                &mut warnings,
            );
            if frame.close == TokenType::RBrace {
                end_declaration(&mut declaration, &mut declaration_chars, &mut warnings);
            }
        } else {
            if let Some(top) = stack.last_mut()
                && !top.name.is_empty()
                && token.kind != TokenType::Whitespace
            {
                top.parts.push(token.clone());
            }
            check_token(
                token,
                index,
                &scan.tokens,
                stack.last(),
                asset_names,
                &mut assets,
                &mut errors,
                &mut warnings,
                &mut declaration,
                &mut declaration_chars,
            );
            if declaration.is_none() && token.kind == TokenType::Ident {
                declaration = Some(token.position());
            }
        }
    }

    while let Some(frame) = stack.pop() {
        check_closed_frame(
            &frame,
            false,
            asset_names,
            &mut assets,
            &mut errors,
            &mut warnings,
        );
        if frame.close == TokenType::RBrace {
            end_declaration(&mut declaration, &mut declaration_chars, &mut warnings);
        }
    }
    end_declaration(&mut declaration, &mut declaration_chars, &mut warnings);

    errors.sort_by_key(|e| (e.line, e.column));
    warnings.sort_by_key(|w| (w.line, w.column));
    GuardReport {
        errors,
        warnings,
        assets: assets.into_iter().collect(),
    }
}

pub(crate) fn end_declaration(
    decl: &mut Option<Position>,
    chars: &mut usize,
    warnings: &mut Vec<GuardIssue>,
) {
    if let Some(pos) = *decl
        && *chars > CONTENT_TEXT_LIMIT
    {
        push_issue(
            warnings,
            GuardCode::ContentText,
            pos,
            format!("{chars} characters of text"),
        );
    }
    *decl = None;
    *chars = 0;
}

pub(crate) fn asset_name(value: &str) -> Option<&str> {
    let name = value.strip_prefix("assets/")?;
    is_theme_asset_name(name).then_some(name)
}

pub(crate) fn is_image_mime(value: &str) -> bool {
    matches!(
        value,
        "image/png" | "image/jpeg" | "image/webp" | "image/gif" | "image/avif" | "image/svg+xml"
    )
}

pub(crate) fn push_issue(
    list: &mut Vec<GuardIssue>,
    code: GuardCode,
    at: Position,
    message: impl Into<String>,
) {
    list.push(GuardIssue {
        code,
        line: at.line,
        column: at.column,
        message: message.into(),
    });
}
