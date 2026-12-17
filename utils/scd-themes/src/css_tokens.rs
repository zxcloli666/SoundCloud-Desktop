pub use crate::css_token_types::{Position, Problem, Scan, Token, TokenType, ascii_lower};
use crate::css_token_types::{
    TextMap, is_name_char, is_name_start, is_newline, is_whitespace, punctuation,
};

pub fn tokenize(css: &str) -> Scan<'_> {
    tokenize_inner(css).0
}

#[cfg(test)]
pub(crate) fn tokenize_work(css: &str) -> (Scan<'_>, usize) {
    tokenize_inner(css)
}

fn tokenize_inner(css: &str) -> (Scan<'_>, usize) {
    let map = TextMap::new(css);
    let mut lexer = Lexer {
        css,
        bytes: css.as_bytes(),
        map: &map,
        pos: 0,
        steps: 0,
        tokens: Vec::new(),
        problems: Vec::new(),
    };
    lexer.run();
    let tokens = lexer.tokens;
    let problems = lexer.problems;
    let steps = lexer.steps;
    (
        Scan {
            tokens,
            problems,
            source: css,
            map,
        },
        steps,
    )
}

pub(crate) struct Lexer<'a> {
    pub(crate) css: &'a str,
    pub(crate) bytes: &'a [u8],
    pub(crate) map: &'a TextMap,
    pub(crate) pos: usize,
    pub(crate) steps: usize,
    pub(crate) tokens: Vec<Token>,
    pub(crate) problems: Vec<Problem>,
}

impl Lexer<'_> {
    fn run(&mut self) {
        loop {
            self.steps += 1;
            self.skip_comments();
            if self.pos >= self.bytes.len() {
                break;
            }
            let start = self.pos;
            let Some(c) = self.char_at(self.pos) else {
                break;
            };
            if is_whitespace(c) {
                while self.char_at(self.pos).is_some_and(is_whitespace) {
                    self.advance_char();
                }
                self.push(TokenType::Whitespace, start, " ".to_owned());
            } else if c == '"' || c == '\'' {
                self.pos += 1;
                self.consume_string(c, start);
            } else if c == '#' {
                self.pos += 1;
                if self.char_at(self.pos).is_some_and(is_name_char) || self.is_escape(self.pos) {
                    let name = self.consume_name();
                    self.push(TokenType::Hash, start, name);
                } else {
                    self.push(TokenType::Delim, start, "#".to_owned());
                }
            } else if let Some(punct) = punctuation(c) {
                self.pos += 1;
                self.push(punct, start, c.to_string());
            } else if matches!(c, 'U' | 'u')
                && self.byte_at(self.pos + 1) == Some(b'+')
                && self
                    .byte_at(self.pos + 2)
                    .is_some_and(|b| b.is_ascii_hexdigit() || b == b'?')
            {
                self.pos += 2;
                self.consume_unicode_range(start);
            } else if self.starts_number(self.pos) {
                self.consume_numeric(start);
            } else if self.css[self.pos..].starts_with("-->") {
                self.pos += 3;
                self.push(TokenType::Cdc, start, "-->".to_owned());
            } else if self.starts_ident(self.pos) {
                self.consume_ident_like(start);
            } else if self.css[self.pos..].starts_with("<!--") {
                self.pos += 4;
                self.push(TokenType::Cdo, start, "<!--".to_owned());
            } else if c == '@' && self.starts_ident(self.pos + 1) {
                self.pos += 1;
                let name = self.consume_name();
                self.push(TokenType::AtKeyword, start, name);
            } else {
                if c == '\\' {
                    self.problem(start, "backslash before a newline");
                }
                let ch = self.advance_char().unwrap_or('\u{fffd}');
                self.push(TokenType::Delim, start, ch.to_string());
            }
        }
    }

    pub(crate) fn byte_at(&self, i: usize) -> Option<u8> {
        self.bytes.get(i).copied()
    }

    pub(crate) fn char_at(&self, i: usize) -> Option<char> {
        let ch = self.css.get(i..)?.chars().next()?;
        Some(if ch == '\0' { '\u{fffd}' } else { ch })
    }

    pub(crate) fn advance_char(&mut self) -> Option<char> {
        let ch = self.css.get(self.pos..)?.chars().next()?;
        self.pos += ch.len_utf8();
        self.steps += 1;
        Some(if ch == '\0' { '\u{fffd}' } else { ch })
    }

    pub(crate) fn newline_len(&self, i: usize) -> usize {
        if self.byte_at(i) == Some(b'\r') && self.byte_at(i + 1) == Some(b'\n') {
            2
        } else if self.char_at(i).is_some_and(is_newline) {
            1
        } else {
            0
        }
    }

    pub(crate) fn is_escape(&self, i: usize) -> bool {
        self.byte_at(i) == Some(b'\\') && !self.char_at(i + 1).is_some_and(is_newline)
    }

    pub(crate) fn starts_ident(&self, i: usize) -> bool {
        let Some(c) = self.char_at(i) else {
            return false;
        };
        if c == '-' {
            self.char_at(i + 1)
                .is_some_and(|next| is_name_start(next) || next == '-')
                || self.is_escape(i + 1)
        } else {
            is_name_start(c) || self.is_escape(i)
        }
    }

    fn starts_number(&self, i: usize) -> bool {
        let Some(b) = self.byte_at(i) else {
            return false;
        };
        if b == b'+' || b == b'-' {
            self.byte_at(i + 1).is_some_and(|x| x.is_ascii_digit())
                || (self.byte_at(i + 1) == Some(b'.')
                    && self.byte_at(i + 2).is_some_and(|x| x.is_ascii_digit()))
        } else if b == b'.' {
            self.byte_at(i + 1).is_some_and(|x| x.is_ascii_digit())
        } else {
            b.is_ascii_digit()
        }
    }

    pub(crate) fn push(&mut self, kind: TokenType, start: usize, value: String) {
        let pos = self.map.locate(start, self.css.len());
        self.tokens.push(Token {
            kind,
            start,
            end: self.pos,
            value,
            line: pos.line,
            column: pos.column,
        });
    }

    pub(crate) fn problem(&mut self, offset: usize, message: &'static str) {
        self.problems.push(Problem { offset, message });
    }

    pub(crate) fn consume_escape(&mut self) -> char {
        let Some(c) = self.char_at(self.pos) else {
            self.problem(self.pos.saturating_sub(1), "backslash at end of file");
            return '\u{fffd}';
        };
        if !c.is_ascii_hexdigit() {
            return self.advance_char().unwrap_or('\u{fffd}');
        }
        let start = self.pos;
        while self.pos - start < 6
            && self
                .byte_at(self.pos)
                .is_some_and(|b| b.is_ascii_hexdigit())
        {
            self.pos += 1;
        }
        let code = u32::from_str_radix(&self.css[start..self.pos], 16).unwrap_or(0);
        if self.char_at(self.pos).is_some_and(is_whitespace) {
            self.pos += self.newline_len(self.pos).max(1);
        }
        if code == 0 || (0xd800..=0xdfff).contains(&code) || code > 0x10ffff {
            '\u{fffd}'
        } else {
            char::from_u32(code).unwrap_or('\u{fffd}')
        }
    }

    pub(crate) fn consume_name(&mut self) -> String {
        let mut name = String::new();
        loop {
            if let Some(c) = self.char_at(self.pos)
                && is_name_char(c)
            {
                name.push(c);
                self.advance_char();
            } else if self.is_escape(self.pos) {
                self.pos += 1;
                name.push(self.consume_escape());
            } else {
                return name;
            }
        }
    }

    fn skip_comments(&mut self) {
        while self.css[self.pos..].starts_with("/*") {
            match self.css[self.pos + 2..].find("*/") {
                Some(rel) => self.pos += 2 + rel + 2,
                None => {
                    self.problem(self.pos, "unterminated comment");
                    self.pos = self.bytes.len();
                    return;
                }
            }
        }
    }
}
