use std::collections::HashMap;

use unicode_normalization::UnicodeNormalization;

const MMS_VOCAB: &str = "-aienoutsrmkldghybpwcvjzf'qx";
const CYRILLIC_SRC: &str = "абвгдежзийклмнопрстуфхцчшщъыьэюяёіїєґў";
const CYRILLIC_LAT: [&str; 38] = [
    "a", "b", "v", "g", "d", "e", "zh", "z", "i", "i", "k", "l", "m", "n", "o", "p", "r", "s", "t",
    "u", "f", "kh", "ts", "ch", "sh", "shch", "", "y", "'", "e", "yu", "ya", "e", "i", "i", "e",
    "g", "u",
];
const DIGITS_EN: [&str; 10] = [
    "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine",
];
const DIGITS_RU: [&str; 10] = [
    "nol", "odin", "dva", "tri", "chetyre", "pyat", "shest", "sem", "vosem", "devyat",
];
const DIGITS_RU_CYR: [&str; 10] = [
    "ноль",
    "один",
    "два",
    "три",
    "четыре",
    "пять",
    "шесть",
    "семь",
    "восемь",
    "девять",
];

pub fn is_section_header(line: &str) -> bool {
    let Some(inner) = line.strip_prefix('[').and_then(|s| s.strip_suffix(']')) else {
        return false;
    };
    !inner.contains('[') && !inner.contains(']')
}

pub fn strip_leading_timestamps(mut line: &str) -> &str {
    loop {
        let trimmed = line.trim_start();
        let Some(after_open) = trimmed.strip_prefix('[') else {
            return trimmed;
        };
        let Some((tag, rest)) = after_open.split_once(']') else {
            return trimmed;
        };
        if !is_lrc_timestamp(tag) {
            return trimmed;
        }
        line = rest;
    }
}

fn is_lrc_timestamp(tag: &str) -> bool {
    let Some((mins, secs)) = tag.split_once(':') else {
        return false;
    };
    !mins.is_empty()
        && mins.bytes().all(|b| b.is_ascii_digit())
        && !secs.is_empty()
        && secs
            .bytes()
            .all(|b| b.is_ascii_digit() || b == b'.' || b == b',')
}

pub fn strip_inline_brackets(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut depth = 0usize;
    for ch in line.chars() {
        match ch {
            '[' => depth += 1,
            ']' => depth = depth.saturating_sub(1),
            _ if depth == 0 => out.push(ch),
            _ => {}
        }
    }
    out
}

fn has_cyrillic(text: &str) -> bool {
    text.chars().any(|c| ('\u{0400}'..='\u{04FF}').contains(&c))
}

fn romanize_char(c: char) -> &'static str {
    if let Some(idx) = CYRILLIC_SRC.chars().position(|x| x == c) {
        return CYRILLIC_LAT[idx];
    }
    match c {
        'ß' => "ss",
        'æ' => "ae",
        'œ' => "oe",
        'ø' => "o",
        'ł' => "l",
        'đ' | 'ð' => "d",
        'þ' => "th",
        'ı' => "i",
        _ => "",
    }
}

pub fn tokenize_mms(line: &str) -> Vec<usize> {
    let lower: String = line.chars().flat_map(char::to_lowercase).collect();
    let digits = if has_cyrillic(&lower) {
        DIGITS_RU
    } else {
        DIGITS_EN
    };
    let mut out = String::with_capacity(lower.len() * 2);
    for ch in lower.chars() {
        if let Some(d) = ch.to_digit(10) {
            out.push_str(digits[d as usize]);
            continue;
        }
        if ch.is_ascii_alphabetic() || ch == '\'' || ch == '’' {
            out.push(if ch == '’' { '\'' } else { ch });
            continue;
        }
        let mapped = romanize_char(ch);
        if !mapped.is_empty() {
            out.push_str(mapped);
            continue;
        }
        for decomposed in ch.nfkd() {
            if decomposed.is_ascii_alphabetic() {
                out.push(decomposed);
            }
        }
    }
    out.chars()
        .filter_map(|c| MMS_VOCAB.find(c))
        .filter(|&i| i > 0)
        .collect()
}

pub fn tokenize_native(
    line: &str,
    tokens: &HashMap<String, usize>,
    max_chars: usize,
) -> Vec<usize> {
    let lower: String = line.nfkc().flat_map(char::to_lowercase).collect();
    let digits = if has_cyrillic(&lower) {
        DIGITS_RU_CYR
    } else {
        DIGITS_EN
    };
    let mut expanded = String::with_capacity(lower.len() * 2);
    for ch in lower.chars() {
        if let Some(d) = ch.to_digit(10) {
            expanded.push(' ');
            expanded.push_str(digits[d as usize]);
            expanded.push(' ');
        } else if ch == '’' {
            expanded.push('\'');
        } else if ch.is_alphanumeric() || ch == '\'' || ch.is_whitespace() {
            expanded.push(ch);
        } else {
            expanded.push(' ');
        }
    }
    let space_id = tokens.get(" ").copied();
    let mut out = Vec::new();
    for word in expanded.split_whitespace() {
        let before = out.len();
        if !out.is_empty()
            && let Some(sp) = space_id
        {
            out.push(sp);
        }
        let after_space = out.len();
        let chars: Vec<char> = word.chars().collect();
        let mut pos = 0usize;
        while pos < chars.len() {
            let max_end = (pos + max_chars).min(chars.len());
            let mut matched = None;
            for end in (pos + 1..=max_end).rev() {
                let slice: String = chars[pos..end].iter().collect();
                if let Some(&id) = tokens.get(&slice) {
                    matched = Some((end, id));
                    break;
                }
            }
            if let Some((end, id)) = matched {
                out.push(id);
                pos = end;
            } else {
                for base in chars[pos].nfkd().filter(|c| c.is_alphanumeric()) {
                    let s = base.to_string();
                    if let Some(&id) = tokens.get(&s) {
                        out.push(id);
                    }
                }
                pos += 1;
            }
        }
        if out.len() == after_space {
            out.truncate(before);
        }
    }
    out
}
