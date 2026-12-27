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

pub fn strip_inline_word_tags(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut rest = line;
    while let Some(open) = rest.find('<') {
        out.push_str(&rest[..open]);
        let tail = &rest[open + 1..];
        if let Some((tag, after)) = tail.split_once('>')
            && is_lrc_timestamp(tag)
        {
            rest = after;
            continue;
        }
        out.push('<');
        rest = tail;
    }
    out.push_str(rest);
    out
}

fn is_lrc_timestamp(tag: &str) -> bool {
    let Some((mins, rest)) = tag.split_once(':') else {
        return false;
    };
    let (secs, frac) = match rest.split_once(['.', ',', ':']) {
        Some((s, f)) => (s, Some(f)),
        None => (rest, None),
    };
    (1..=3).contains(&mins.len())
        && mins.bytes().all(|b| b.is_ascii_digit())
        && secs.len() == 2
        && secs.bytes().all(|b| b.is_ascii_digit())
        && secs < "60"
        && frac.is_none_or(|f| (1..=3).contains(&f.len()) && f.bytes().all(|b| b.is_ascii_digit()))
}

pub fn has_cyrillic(text: &str) -> bool {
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

pub fn tokenize_mms_word(word: &str, cyrillic: bool) -> Vec<usize> {
    let lower: String = word.chars().flat_map(char::to_lowercase).collect();
    let digits = if cyrillic { DIGITS_RU } else { DIGITS_EN };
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

pub fn tokenize_native_word(
    word: &str,
    cyrillic: bool,
    tokens: &HashMap<String, usize>,
    max_chars: usize,
) -> Vec<usize> {
    let lower: String = word.nfkc().flat_map(char::to_lowercase).collect();
    let digits = if cyrillic { DIGITS_RU_CYR } else { DIGITS_EN };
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
    for piece in expanded.split_whitespace() {
        let before = out.len();
        if !out.is_empty()
            && let Some(sp) = space_id
        {
            out.push(sp);
        }
        let after_space = out.len();
        let chars: Vec<char> = piece.chars().collect();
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

#[cfg(test)]
pub fn tokenize_mms(line: &str) -> Vec<usize> {
    tokenize_mms_word(line, has_cyrillic(line))
}
