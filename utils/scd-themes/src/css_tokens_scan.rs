use crate::css_token_types::{TokenType, is_newline, is_non_printable, is_whitespace};
use crate::css_tokens::Lexer;

impl Lexer<'_> {
    pub(crate) fn consume_numeric(&mut self, start: usize) {
        if matches!(self.byte_at(self.pos), Some(b'+' | b'-')) {
            self.pos += 1;
        }
        while self.byte_at(self.pos).is_some_and(|b| b.is_ascii_digit()) {
            self.pos += 1;
        }
        if self.byte_at(self.pos) == Some(b'.')
            && self
                .byte_at(self.pos + 1)
                .is_some_and(|b| b.is_ascii_digit())
        {
            self.pos += 2;
            while self.byte_at(self.pos).is_some_and(|b| b.is_ascii_digit()) {
                self.pos += 1;
            }
        }
        if matches!(self.byte_at(self.pos), Some(b'E' | b'e')) {
            let sign = usize::from(matches!(self.byte_at(self.pos + 1), Some(b'+' | b'-')));
            if self
                .byte_at(self.pos + 1 + sign)
                .is_some_and(|b| b.is_ascii_digit())
            {
                self.pos += 2 + sign;
                while self.byte_at(self.pos).is_some_and(|b| b.is_ascii_digit()) {
                    self.pos += 1;
                }
            }
        }
        if self.starts_ident(self.pos) {
            let unit = self.consume_name();
            self.push(TokenType::Dimension, start, unit);
        } else if self.byte_at(self.pos) == Some(b'%') {
            self.pos += 1;
            let raw = self.css[start..self.pos].to_owned();
            self.push(TokenType::Percentage, start, raw);
        } else {
            let raw = self.css[start..self.pos].to_owned();
            self.push(TokenType::Number, start, raw);
        }
    }

    pub(crate) fn consume_unicode_range(&mut self, start: usize) {
        let mut count = 0;
        while count < 6
            && self
                .byte_at(self.pos)
                .is_some_and(|b| b.is_ascii_hexdigit())
        {
            self.pos += 1;
            count += 1;
        }
        let mut wildcard = false;
        while count < 6 && self.byte_at(self.pos) == Some(b'?') {
            self.pos += 1;
            count += 1;
            wildcard = true;
        }
        if !wildcard
            && self.byte_at(self.pos) == Some(b'-')
            && self
                .byte_at(self.pos + 1)
                .is_some_and(|b| b.is_ascii_hexdigit())
        {
            self.pos += 1;
            let mut end_count = 0;
            while end_count < 6
                && self
                    .byte_at(self.pos)
                    .is_some_and(|b| b.is_ascii_hexdigit())
            {
                self.pos += 1;
                end_count += 1;
            }
        }
        let raw = self.css[start..self.pos].to_owned();
        self.push(TokenType::UnicodeRange, start, raw);
    }

    pub(crate) fn consume_bad_url(&mut self, start: usize) {
        self.problem(start, "bad url");
        while let Some(c) = self.char_at(self.pos) {
            if c == ')' {
                self.pos += 1;
                break;
            }
            if self.is_escape(self.pos) {
                self.pos += 1;
                self.consume_escape();
            } else {
                self.advance_char();
            }
        }
        self.push(TokenType::BadUrl, start, String::new());
    }

    pub(crate) fn consume_url(&mut self, start: usize) {
        let mut value = String::new();
        while self.char_at(self.pos).is_some_and(is_whitespace) {
            self.advance_char();
        }
        loop {
            let Some(c) = self.char_at(self.pos) else {
                self.problem(start, "unterminated url");
                self.push(TokenType::Url, start, value);
                return;
            };
            if c == ')' {
                self.pos += 1;
                self.push(TokenType::Url, start, value);
                return;
            }
            if is_whitespace(c) {
                while self.char_at(self.pos).is_some_and(is_whitespace) {
                    self.advance_char();
                }
                if matches!(self.char_at(self.pos), Some(')') | None) {
                    continue;
                }
                self.consume_bad_url(start);
                return;
            }
            if matches!(c, '"' | '\'' | '(') || is_non_printable(c) {
                self.consume_bad_url(start);
                return;
            }
            if c == '\\' {
                if !self.is_escape(self.pos) {
                    self.consume_bad_url(start);
                    return;
                }
                self.pos += 1;
                value.push(self.consume_escape());
            } else {
                value.push(c);
                self.advance_char();
            }
        }
    }

    pub(crate) fn consume_ident_like(&mut self, start: usize) {
        let name = self.consume_name();
        if self.byte_at(self.pos) != Some(b'(') {
            self.push(TokenType::Ident, start, name);
            return;
        }
        self.pos += 1;
        if !name.eq_ignore_ascii_case("url") {
            self.push(TokenType::Function, start, name);
            return;
        }
        while self.char_at(self.pos).is_some_and(is_whitespace)
            && self.char_at(self.pos + 1).is_some_and(is_whitespace)
        {
            self.pos += 1;
        }
        let next = if self.char_at(self.pos).is_some_and(is_whitespace) {
            self.char_at(self.pos + 1)
        } else {
            self.char_at(self.pos)
        };
        if matches!(next, Some('"' | '\'')) {
            self.push(TokenType::Function, start, name);
        } else {
            self.consume_url(start);
        }
    }

    pub(crate) fn consume_string(&mut self, quote: char, start: usize) {
        let mut value = String::new();
        loop {
            let Some(c) = self.char_at(self.pos) else {
                self.problem(start, "unterminated string");
                self.push(TokenType::String, start, value);
                return;
            };
            if c == quote {
                self.pos += 1;
                self.push(TokenType::String, start, value);
                return;
            }
            if is_newline(c) {
                self.problem(start, "newline in string");
                self.push(TokenType::BadString, start, value);
                return;
            }
            if c == '\\' {
                if self.pos + 1 >= self.bytes.len() {
                    self.pos += 1;
                } else if self.char_at(self.pos + 1).is_some_and(is_newline) {
                    self.pos += 1 + self.newline_len(self.pos + 1);
                } else {
                    self.pos += 1;
                    value.push(self.consume_escape());
                }
            } else {
                value.push(c);
                self.advance_char();
            }
        }
    }
}
