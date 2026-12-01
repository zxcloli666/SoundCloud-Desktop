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
    pub(crate) lines: Vec<usize>,
}

impl Scan<'_> {
    pub fn locate(&self, offset: usize) -> Position {
        locate_in(self.source, &self.lines, offset)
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

pub(crate) fn line_starts(text: &str) -> Vec<usize> {
    let bytes = text.as_bytes();
    let mut starts = vec![0];
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'\r' && bytes.get(i + 1) == Some(&b'\n') {
            i += 2;
            starts.push(i);
        } else if matches!(b, b'\n' | b'\r' | 0x0c) {
            i += 1;
            starts.push(i);
        } else {
            i += 1;
        }
    }
    starts
}

pub(crate) fn locate_in(source: &str, lines: &[usize], offset: usize) -> Position {
    let idx = lines
        .partition_point(|&start| start <= offset)
        .saturating_sub(1);
    let line_start = lines[idx];
    let bounded = offset.min(source.len());
    let column = source
        .get(line_start..bounded)
        .map_or(1, |slice| slice.chars().count() + 1);
    Position {
        line: idx + 1,
        column,
    }
}
