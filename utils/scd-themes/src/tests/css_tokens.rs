use std::time::{Duration, Instant};

use crate::css_rewrite::strip_remote_css;
use crate::css_tokens::{Position, TokenType, tokenize};

#[test]
fn tokenizes_basic_css_constructs() {
    let scan = tokenize("@media (min-width: 900px) { #app { width: 50%; opacity: .5; } }");
    assert!(scan.problems.is_empty());
    let kinds: Vec<TokenType> = scan
        .tokens
        .iter()
        .filter(|t| t.kind != TokenType::Whitespace)
        .map(|t| t.kind)
        .collect();
    assert_eq!(
        kinds,
        vec![
            TokenType::AtKeyword,
            TokenType::LParen,
            TokenType::Ident,
            TokenType::Colon,
            TokenType::Dimension,
            TokenType::RParen,
            TokenType::LBrace,
            TokenType::Hash,
            TokenType::LBrace,
            TokenType::Ident,
            TokenType::Colon,
            TokenType::Percentage,
            TokenType::Semicolon,
            TokenType::Ident,
            TokenType::Colon,
            TokenType::Number,
            TokenType::Semicolon,
            TokenType::RBrace,
            TokenType::RBrace,
        ]
    );
}

#[test]
fn decodes_hex_and_simple_escapes() {
    let scan = tokenize(r"@\69mport \75 rl(assets/a.webp); .a\:b { content: '\2022 '; }");
    assert!(scan.problems.is_empty());
    assert_eq!(scan.tokens[0].kind, TokenType::AtKeyword);
    assert_eq!(scan.tokens[0].value, "import");
    assert_eq!(scan.tokens[2].kind, TokenType::Url);
    assert_eq!(scan.tokens[2].value, "assets/a.webp");
    let str_tok = scan
        .tokens
        .iter()
        .find(|t| t.kind == TokenType::String)
        .unwrap();
    assert_eq!(str_tok.value, "\u{2022}");
}

#[test]
fn handles_strings_urls_unicode_range_cdo_cdc_and_nul() {
    let scan = tokenize("<!-- U+0000-00FF U+1F?? url(  \"a.png\" ) url(a.png) -->");
    assert!(scan.problems.is_empty());
    let non_ws: Vec<_> = scan
        .tokens
        .iter()
        .filter(|t| t.kind != TokenType::Whitespace)
        .collect();
    assert_eq!(non_ws[0].kind, TokenType::Cdo);
    assert_eq!(non_ws[1].kind, TokenType::UnicodeRange);
    assert_eq!(non_ws[2].kind, TokenType::UnicodeRange);
    assert_eq!(non_ws[3].kind, TokenType::Function);
    assert_eq!(non_ws[4].kind, TokenType::String);
    assert_eq!(non_ws[5].kind, TokenType::RParen);
    assert_eq!(non_ws[6].kind, TokenType::Url);
    assert_eq!(non_ws[7].kind, TokenType::Cdc);

    let nul = tokenize("a{content:\"\0\"}");
    let val = nul
        .tokens
        .iter()
        .find(|t| t.kind == TokenType::String)
        .unwrap();
    assert_eq!(val.value, "\u{fffd}");
}

#[test]
fn reports_lex_problems_and_positions() {
    let bad_str = tokenize("a{\n  content:\"line\n\"}");
    assert!(
        bad_str
            .problems
            .iter()
            .any(|p| p.message == "newline in string")
    );
    assert!(
        bad_str
            .tokens
            .iter()
            .any(|t| t.kind == TokenType::BadString)
    );

    let bad_url = tokenize("a{b:url(x y)}");
    assert!(bad_url.problems.iter().any(|p| p.message == "bad url"));
    assert!(bad_url.tokens.iter().any(|t| t.kind == TokenType::BadUrl));

    let comment = tokenize("a{}/* open");
    assert!(
        comment
            .problems
            .iter()
            .any(|p| p.message == "unterminated comment")
    );

    let loc = tokenize("a\r\nb\nc");
    assert_eq!(loc.locate(0), Position { line: 1, column: 1 });
    assert_eq!(loc.locate(3), Position { line: 2, column: 1 });
    assert_eq!(loc.locate(5), Position { line: 3, column: 1 });
}

#[test]
fn positions_count_chars_not_bytes_on_every_line() {
    let css = "\u{e9}\u{1f600}a{b:c}\r\n\u{448}\u{448} d\n\u{c}x";
    let scan = tokenize(css);
    let at = |value: &str| {
        let token = scan.tokens.iter().find(|t| t.value == value).unwrap();
        (token.line, token.column)
    };
    assert_eq!(at("{"), (1, 4));
    assert_eq!(at("c"), (1, 7));
    assert_eq!(at("d"), (2, 4));
    assert_eq!(at("x"), (4, 1));
    let d = css.find('d').unwrap();
    assert_eq!(scan.locate(d), Position { line: 2, column: 4 });
    assert_eq!(scan.locate(css.len() + 10), Position { line: 4, column: 2 });
}

fn fastest_pair(short: impl Fn(), long: impl Fn()) -> (Duration, Duration) {
    let mut best = (Duration::MAX, Duration::MAX);
    for _ in 0..7 {
        let started = Instant::now();
        short();
        best.0 = best.0.min(started.elapsed());
        let started = Instant::now();
        long();
        best.1 = best.1.min(started.elapsed());
    }
    best
}

#[test]
fn tokenizer_and_strip_stay_linear_on_one_long_line() {
    let small = "@import (".repeat(5_000);
    let large = small.repeat(64);
    let (short, long) = fastest_pair(
        || {
            strip_remote_css(&small);
        },
        || {
            strip_remote_css(&large);
        },
    );
    let ratio = long.as_secs_f64() / short.as_secs_f64().max(1e-6);
    assert!(
        ratio < 1024.0,
        "64x input took {ratio:.1}x the time, quadratic would be 4096x"
    );
}
