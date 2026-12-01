#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenType {
    Ident,
    Function,
    AtKeyword,
    Hash,
    String,
    BadString,
    Url,
    BadUrl,
    Delim,
    Number,
    Percentage,
    Dimension,
    UnicodeRange,
    Whitespace,
    Cdo,
    Cdc,
    Colon,
    Semicolon,
    Comma,
    LParen,
    RParen,
    LBracket,
    RBracket,
    LBrace,
    RBrace,
}

impl TokenType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ident => "ident",
            Self::Function => "function",
            Self::AtKeyword => "at-keyword",
            Self::Hash => "hash",
            Self::String => "string",
            Self::BadString => "bad-string",
            Self::Url => "url",
            Self::BadUrl => "bad-url",
            Self::Delim => "delim",
            Self::Number => "number",
            Self::Percentage => "percentage",
            Self::Dimension => "dimension",
            Self::UnicodeRange => "unicode-range",
            Self::Whitespace => "whitespace",
            Self::Cdo => "cdo",
            Self::Cdc => "cdc",
            Self::Colon => "colon",
            Self::Semicolon => "semicolon",
            Self::Comma => "comma",
            Self::LParen => "(",
            Self::RParen => ")",
            Self::LBracket => "[",
            Self::RBracket => "]",
            Self::LBrace => "{",
            Self::RBrace => "}",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Position {
    pub line: usize,
    pub column: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub kind: TokenType,
    pub start: usize,
    pub end: usize,
    pub value: String,
    pub line: usize,
    pub column: usize,
}

impl Token {
    pub fn position(&self) -> Position {
        Position {
            line: self.line,
            column: self.column,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    pub offset: usize,
    pub message: &'static str,
}

pub struct Scan<'a> {
    pub tokens: Vec<Token>,
    pub problems: Vec<Problem>,
    pub(crate) source: &'a str,
    pub(crate) map: TextMap,
}

impl Scan<'_> {
    pub fn locate(&self, offset: usize) -> Position {
        self.map.locate(offset, self.source.len())
    }
}

pub fn ascii_lower(text: &str) -> String {
    text.to_ascii_lowercase()
}

pub(crate) fn punctuation(c: char) -> Option<TokenType> {
    match c {
        '(' => Some(TokenType::LParen),
        ')' => Some(TokenType::RParen),
        ',' => Some(TokenType::Comma),
        ':' => Some(TokenType::Colon),
        ';' => Some(TokenType::Semicolon),
        '[' => Some(TokenType::LBracket),
        ']' => Some(TokenType::RBracket),
        '{' => Some(TokenType::LBrace),
        '}' => Some(TokenType::RBrace),
        _ => None,
    }
}

pub(crate) fn is_newline(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\x0c')
}

pub(crate) fn is_whitespace(c: char) -> bool {
    matches!(c, ' ' | '\t') || is_newline(c)
}

pub(crate) fn is_name_start(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_' || (c as u32) >= 0x80
}

pub(crate) fn is_name_char(c: char) -> bool {
    is_name_start(c) || c.is_ascii_digit() || c == '-'
}

pub(crate) fn is_non_printable(c: char) -> bool {
    let n = c as u32;
    n <= 8 || n == 11 || (14..=31).contains(&n) || n == 127
}

pub(crate) struct TextMap {
    lines: Vec<usize>,
    wide: Vec<(usize, usize)>,
}

impl TextMap {
    pub(crate) fn new(text: &str) -> Self {
        let bytes = text.as_bytes();
        let mut lines = vec![0];
        let mut i = 0;
        while i < bytes.len() {
            let b = bytes[i];
            if b == b'\r' && bytes.get(i + 1) == Some(&b'\n') {
                i += 2;
                lines.push(i);
            } else if matches!(b, b'\n' | b'\r' | 0x0c) {
                i += 1;
                lines.push(i);
            } else {
                i += 1;
            }
        }
        let mut wide = Vec::new();
        let mut extra = 0usize;
        for (offset, ch) in text.char_indices() {
            if ch.len_utf8() > 1 {
                extra += ch.len_utf8() - 1;
                wide.push((offset, extra));
            }
        }
        Self { lines, wide }
    }

    pub(crate) fn locate(&self, offset: usize, len: usize) -> Position {
        let idx = self
            .lines
            .partition_point(|&start| start <= offset)
            .saturating_sub(1);
        let line_start = self.lines[idx];
        let bounded = offset.min(len).max(line_start);
        let bytes = bounded - line_start;
        let extra = self.extra_before(bounded) - self.extra_before(line_start);
        Position {
            line: idx + 1,
            column: bytes - extra + 1,
        }
    }

    fn extra_before(&self, offset: usize) -> usize {
        let idx = self.wide.partition_point(|&(start, _)| start < offset);
        idx.checked_sub(1).map_or(0, |last| self.wide[last].1)
    }
}
