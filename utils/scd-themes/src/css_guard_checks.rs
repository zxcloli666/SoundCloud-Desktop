use std::collections::BTreeSet;

use crate::css_data_uri::check_url;
use crate::css_guard::{
    ALLOWED_AT_RULES, BANNED_PROPERTIES, GuardCode, GuardIssue, IMAGE_SET_FUNCTIONS,
    end_declaration, is_image_mime, push_issue,
};
use crate::css_tokens::{Position, Token, TokenType, ascii_lower};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum FrameKind {
    Url,
    Type,
    Other,
}

pub(crate) struct Frame {
    pub id: usize,
    pub open: Token,
    pub name: String,
    pub close: TokenType,
    pub kind: FrameKind,
    pub image_set_id: Option<usize>,
    pub image_set_name: Option<String>,
    pub parts: Vec<Token>,
}

pub(crate) fn open_frame(
    token: &Token,
    close: TokenType,
    parent: Option<&Frame>,
    next_id: &mut usize,
) -> Frame {
    let name = if token.kind == TokenType::Function {
        ascii_lower(&token.value)
    } else {
        String::new()
    };
    let parent_name = parent.map(|top| top.name.as_str()).unwrap_or("");
    let type_arg = name == "type" && IMAGE_SET_FUNCTIONS.contains(&parent_name);
    let kind = if name == "url" {
        FrameKind::Url
    } else if type_arg {
        FrameKind::Type
    } else {
        FrameKind::Other
    };
    let id = *next_id;
    *next_id += 1;
    let (image_set_id, image_set_name) = if IMAGE_SET_FUNCTIONS.contains(&name.as_str()) {
        (Some(id), Some(name.clone()))
    } else if let Some(top) = parent {
        (top.image_set_id, top.image_set_name.clone())
    } else {
        (None, None)
    };
    Frame {
        id,
        open: token.clone(),
        name,
        close,
        kind,
        image_set_id,
        image_set_name,
        parts: Vec::new(),
    }
}

pub(crate) fn closer_for(kind: TokenType) -> Option<TokenType> {
    match kind {
        TokenType::Function | TokenType::LParen => Some(TokenType::RParen),
        TokenType::LBracket => Some(TokenType::RBracket),
        TokenType::LBrace => Some(TokenType::RBrace),
        _ => None,
    }
}

pub(crate) fn is_single_string(parts: &[Token]) -> bool {
    parts.len() == 1 && parts[0].kind == TokenType::String
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn check_token(
    token: &Token,
    index: usize,
    tokens: &[Token],
    top: Option<&Frame>,
    asset_names: &[&str],
    assets: &mut BTreeSet<String>,
    errors: &mut Vec<GuardIssue>,
    warnings: &mut Vec<GuardIssue>,
    declaration: &mut Option<Position>,
    declaration_chars: &mut usize,
) {
    match token.kind {
        TokenType::AtKeyword => {
            if !ALLOWED_AT_RULES.contains(&ascii_lower(&token.value).as_str()) {
                push_issue(
                    errors,
                    GuardCode::AtRule,
                    token.position(),
                    format!("@{} is not allowed", token.value),
                );
            }
        }
        TokenType::Url => {
            check_url(
                &token.value,
                token.position(),
                asset_names,
                assets,
                errors,
                warnings,
            );
        }
        TokenType::RParen | TokenType::RBracket | TokenType::RBrace => {
            push_issue(
                errors,
                GuardCode::Unbalanced,
                token.position(),
                format!("unexpected {}", token.kind.as_str()),
            );
        }
        TokenType::Semicolon => end_declaration(declaration, declaration_chars, warnings),
        TokenType::String => {
            let checked_on_close =
                top.is_some_and(|f| matches!(f.kind, FrameKind::Url | FrameKind::Type));
            if let Some(top) = top
                && let Some(is_name) = &top.image_set_name
                && !checked_on_close
            {
                push_issue(
                    errors,
                    GuardCode::ImageSet,
                    token.position(),
                    format!("strings are not allowed in {is_name}()"),
                );
            }
            if top.is_none_or(|f| f.name != "url" && f.name != "type") {
                *declaration_chars += token.value.encode_utf16().count();
            }
        }
        TokenType::Ident if BANNED_PROPERTIES.contains(&ascii_lower(&token.value).as_str()) => {
            let mut next = index + 1;
            while tokens
                .get(next)
                .is_some_and(|t| t.kind == TokenType::Whitespace)
            {
                next += 1;
            }
            if tokens.get(next).is_some_and(|t| t.kind == TokenType::Colon) {
                push_issue(
                    errors,
                    GuardCode::Property,
                    token.position(),
                    format!("{} is not allowed", token.value),
                );
            }
        }
        _ => {}
    }
}

pub(crate) fn check_closed_frame(
    frame: &Frame,
    closed: bool,
    asset_names: &[&str],
    assets: &mut BTreeSet<String>,
    errors: &mut Vec<GuardIssue>,
    warnings: &mut Vec<GuardIssue>,
) {
    if !closed {
        let label = if frame.name.is_empty() {
            frame.open.kind.as_str()
        } else {
            frame.name.as_str()
        };
        push_issue(
            errors,
            GuardCode::Unbalanced,
            frame.open.position(),
            format!("unclosed {label}"),
        );
    }
    if frame.kind == FrameKind::Url {
        if is_single_string(&frame.parts) {
            check_url(
                &frame.parts[0].value,
                frame.open.position(),
                asset_names,
                assets,
                errors,
                warnings,
            );
        } else {
            push_issue(
                errors,
                GuardCode::Url,
                frame.open.position(),
                "url() must hold one string",
            );
        }
    } else if frame.kind == FrameKind::Type {
        if !is_single_string(&frame.parts) || !is_image_mime(&frame.parts[0].value) {
            push_issue(
                errors,
                GuardCode::ImageSet,
                frame.open.position(),
                "type() must name an image type",
            );
        }
    } else if frame.name == "attr" {
        let plain = frame
            .parts
            .first()
            .is_some_and(|name| name.kind == TokenType::Ident)
            && (frame.parts.len() == 1
                || (frame.parts.len() == 3
                    && frame.parts[1].kind == TokenType::Comma
                    && frame.parts[2].kind == TokenType::String));
        if !plain {
            push_issue(
                errors,
                GuardCode::Attr,
                frame.open.position(),
                "attr() takes a name and an optional string",
            );
        }
    }
}
