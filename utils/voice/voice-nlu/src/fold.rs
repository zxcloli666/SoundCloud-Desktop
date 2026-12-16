use crate::{dollar, numbers};

const DROPPED: &[&str] = &["the", "зе", "зэ", "and", "и", "ze"];
const LONG_BEFORE: &str = "bcdfgklmnpstvz";
const SHORT_ANYWAY: &[&str] = &["have", "give", "live"];
const READ_AS: &[(&str, &str)] = &[
    ("michael", "maikl"),
    ("girl", "gerl"),
    ("girls", "gerls"),
    ("gucci", "guCi"),
];

pub fn fold(text: &str) -> String {
    let mut key = String::new();
    for word in fold_words(text) {
        key.push_str(&word);
    }
    dedupe(&key)
}

pub fn word_ends(text: &str) -> Vec<usize> {
    let mut key = String::new();
    let mut ends = Vec::new();
    for word in fold_words(text) {
        key.push_str(&word);
        key = dedupe(&key);
        ends.push(key.chars().count());
    }
    ends
}

pub fn fold_words(text: &str) -> Vec<String> {
    let words = split_words(text);
    let words = numbers::merge(&words, true);
    let count = words.len();
    let mut out = Vec::new();
    for w in words.iter() {
        if count > 1 && DROPPED.contains(&w.as_str()) {
            continue;
        }
        let phon = if w.chars().all(|c| c.is_ascii_digit()) {
            w.clone()
        } else if w.chars().any(|c| ('а'..='я').contains(&c) || c == 'ё') {
            cyrillic(w)
        } else {
            latin(&squeeze(w))
        };
        if !phon.is_empty() {
            out.push(dedupe(&phon));
        }
    }
    out
}

fn squeeze(w: &str) -> String {
    let chars: Vec<char> = w.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        let mut j = i;
        while j < chars.len() && chars[j] == chars[i] {
            j += 1;
        }
        let run = j - i;
        let keep = if run >= 3 { 1 } else { run };
        for _ in 0..keep {
            out.push(chars[i]);
        }
        i = j;
    }
    out
}

fn base_letter(c: char) -> char {
    match c {
        'å' | 'ä' | 'á' | 'à' | 'â' | 'ã' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'í' | 'ì' | 'î' | 'ï' => 'i',
        'ö' | 'ó' | 'ò' | 'ô' | 'õ' | 'ø' => 'o',
        'ü' | 'ú' | 'ù' | 'û' => 'u',
        'ñ' => 'n',
        'ç' => 's',
        'š' => 'S',
        'ž' => 'Z',
        'ё' => 'е',
        other => other,
    }
}

fn split_words(text: &str) -> Vec<String> {
    let mut words: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut cur_digit = false;
    for c in dollar::spelled(text).to_lowercase().chars() {
        if matches!(c, '\'' | '’' | '`' | 'ʼ') {
            continue;
        }
        if !c.is_alphanumeric() {
            if !cur.is_empty() {
                words.push(std::mem::take(&mut cur));
            }
            continue;
        }
        let digit = c.is_ascii_digit();
        if !cur.is_empty() && digit != cur_digit {
            words.push(std::mem::take(&mut cur));
        }
        cur_digit = digit;
        cur.push(base_letter(c));
    }
    if !cur.is_empty() {
        words.push(cur);
    }
    words
}

fn dedupe(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        if !out.ends_with(c) || c.is_ascii_digit() {
            out.push(c);
        }
    }
    out
}

fn is_cyr_vowel(c: char) -> bool {
    "аеёиоуыэюя".contains(c)
}

fn cyrillic(word: &str) -> String {
    let chars: Vec<char> = word.chars().collect();
    let mut out = String::new();
    for (i, &c) in chars.iter().enumerate() {
        let prev = if i > 0 { Some(chars[i - 1]) } else { None };
        let next = chars.get(i + 1).copied();
        let piece = match c {
            'а' => "a",
            'б' => "b",
            'в' => "v",
            'г' => "g",
            'д' => "d",
            'е' | 'э' => "e",
            'ё' => "o",
            'ж' => {
                if prev == Some('д') {
                    out.pop();
                    "J"
                } else {
                    "Z"
                }
            }
            'з' => "z",
            'и' | 'ы' => "i",
            'й' => {
                let before_vowel = next.is_some_and(is_cyr_vowel);
                if before_vowel { "" } else { "i" }
            }
            'к' => "k",
            'л' => "l",
            'м' => "m",
            'н' => "n",
            'о' => "o",
            'п' => "p",
            'р' => "r",
            'с' => "s",
            'т' => "t",
            'у' => {
                if i == 0 && next.is_some_and(is_cyr_vowel) {
                    "v"
                } else {
                    "u"
                }
            }
            'ф' => "f",
            'х' => "h",
            'ц' => "c",
            'ч' => "C",
            'ш' | 'щ' => "S",
            'ъ' | 'ь' => "",
            'ю' => "u",
            'я' => "a",
            'a'..='z' | '0'..='9' | 'A'..='Z' => {
                out.push(c);
                continue;
            }
            _ => "",
        };
        out.push_str(piece);
    }
    out
}

fn is_vowel_letter(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u')
}

fn latin(word: &str) -> String {
    if let Some((_, read)) = READ_AS.iter().find(|(spelled, _)| *spelled == word) {
        return (*read).to_owned();
    }
    let c: Vec<char> = word.chars().collect();
    let n = c.len();
    let at = |i: usize, pat: &str| -> bool {
        let p: Vec<char> = pat.chars().collect();
        i + p.len() <= n && c[i..i + p.len()] == p[..]
    };
    let ch = |i: usize| -> char { c.get(i).copied().unwrap_or(' ') };
    let greek = |i: usize| -> bool {
        (i >= 3 && at(i - 3, "psy"))
            || (i >= 2 && at(i - 2, "te"))
            || at(0, "echo")
            || at(i, "chaos")
    };
    let long = |i: usize| -> bool {
        (4..=5).contains(&n)
            && i + 3 == n
            && c[n - 1] == 'e'
            && (i == 0 || !is_vowel_letter(c[i - 1]))
            && (LONG_BEFORE.contains(c[i + 1]) || (c[i] == 'i' && c[i + 1] == 'r'))
            && !SHORT_ANYWAY.contains(&word)
    };
    let mut out = String::new();
    let mut i = 0;
    if at(0, "kn") || at(0, "wr") {
        i = 1;
    } else if at(0, "wh") {
        out.push('v');
        i = 2;
    }
    while i < n {
        let cur = c[i];
        let prev = if i > 0 { ch(i - 1) } else { ' ' };
        let next = ch(i + 1);
        let mut step = 1;
        match cur {
            't' if at(i, "tch") => {
                out.push('C');
                step = 3;
            }
            't' if at(i, "tion") => {
                out.push_str("Sn");
                step = 4;
            }
            't' if at(i, "th") => {
                out.push('s');
                step = 2;
            }
            't' if at(i, "ts") || at(i, "tz") => {
                out.push('c');
                step = 2;
            }
            'c' if at(i, "ch") && greek(i) => {
                out.push('h');
                step = 2;
            }
            'c' if at(i, "chr") || at(i, "chl") => {
                out.push('k');
                step = 2;
            }
            'c' if at(i, "ch") => {
                out.push('C');
                step = 2;
            }
            'c' if at(i, "ck") => {
                out.push('k');
                step = 2;
            }
            'c' if matches!(next, 'e' | 'i' | 'y') => out.push('s'),
            'c' => out.push('k'),
            's' if at(i, "schoo") => {
                out.push_str("sk");
                step = 3;
            }
            's' if at(i, "sch") => {
                out.push_str("Sk");
                step = 3;
            }
            's' if at(i, "sh") => {
                out.push('S');
                step = 2;
            }
            'p' if at(i, "ph") => {
                out.push('f');
                step = 2;
            }
            'g' if at(i, "gh") => {
                let tail = i + 2 >= n || ch(i + 2) == 't';
                if !tail && !is_vowel_letter(prev) {
                    out.push('g');
                }
                if is_vowel_letter(prev) && !tail {
                    out.push('g');
                }
                step = 2;
            }
            'g' if matches!(next, 'e' | 'i' | 'y') && prev != 'g' && !at(i, "gg") => out.push('J'),
            'g' => out.push('g'),
            'd' if at(i, "dge") || at(i, "dgi") => {
                out.push('J');
                step = 2;
            }
            'j' => out.push('J'),
            'q' if at(i, "qu") => {
                out.push_str("kv");
                step = 2;
            }
            'q' => out.push('k'),
            'x' => out.push_str("ks"),
            'z' => out.push('z'),
            'w' => {
                if is_vowel_letter(next) || i == 0 {
                    out.push('v');
                }
            }
            'y' => {
                let silent = (is_vowel_letter(next) && (i == 0 || !is_vowel_letter(prev)))
                    || is_vowel_letter(prev);
                if !silent {
                    out.push('i');
                }
            }
            'e' if i + 1 == n && n > 3 && !is_vowel_letter(prev) && prev != 'y' => {}
            'e' if at(i, "ee") || at(i, "ea") => {
                out.push('i');
                step = 2;
            }
            'e' if at(i, "ei") || at(i, "ey") => {
                out.push_str("ei");
                step = 2;
            }
            'e' if at(i, "ew") => {
                out.push('u');
                step = 2;
            }
            'o' if at(i, "oo") => {
                out.push('u');
                step = 2;
            }
            'o' if at(i, "ou") || at(i, "ow") => {
                out.push_str("au");
                step = 2;
            }
            'o' if at(i, "oa") => {
                out.push('o');
                step = 2;
            }
            'o' if at(i, "oi") || at(i, "oy") => {
                out.push_str("oi");
                step = 2;
            }
            'a' if at(i, "ai") || at(i, "ay") => {
                out.push_str("ei");
                step = 2;
            }
            'a' if at(i, "au") || at(i, "aw") => {
                out.push('o');
                step = 2;
            }
            'i' if at(i, "igh") => {
                out.push_str("ai");
                step = 3;
            }
            'i' if at(i, "iew") => {
                out.push('u');
                step = 3;
            }
            'i' if at(i, "ie") => {
                out.push('i');
                step = 2;
            }
            'u' if at(i, "ui") => {
                out.push('i');
                step = 2;
            }
            'a' if long(i) => out.push_str("ei"),
            'i' if long(i) => out.push_str("ai"),
            'a' | 'e' | 'i' | 'o' | 'u' => out.push(cur),
            'b' | 'd' | 'f' | 'h' | 'k' | 'l' | 'm' | 'n' | 'p' | 'r' | 's' | 't' | 'v' => {
                out.push(cur)
            }
            'A'..='Z' | '0'..='9' => out.push(cur),
            _ => {}
        }
        i += step;
    }
    out
}

pub fn skeleton(key: &str) -> String {
    let mut out = String::new();
    for c in key.chars() {
        let m = match c {
            'a' | 'e' | 'i' | 'o' | 'u' | 'h' => continue,
            'p' => 'b',
            't' => 'd',
            'k' => 'g',
            'f' => 'v',
            'z' | 'c' => 's',
            'Z' | 'C' | 'J' => 'S',
            other => other,
        };
        if !out.ends_with(m) {
            out.push(m);
        }
    }
    out
}

fn is_vowel(c: char) -> bool {
    is_vowel_letter(c)
}

fn sub_cost(a: char, b: char) -> f32 {
    if a == b {
        return 0.0;
    }
    if is_vowel(a) && is_vowel(b) {
        return match (a, b) {
            ('a', 'o') | ('o', 'a') | ('e', 'i') | ('i', 'e') => 0.2,
            ('o', 'u') | ('u', 'o') | ('a', 'e') | ('e', 'a') => 0.3,
            _ => 0.4,
        };
    }
    if is_vowel(a) != is_vowel(b) {
        let pair = if is_vowel(a) { (b, a) } else { (a, b) };
        return match pair {
            ('v', 'u') => 0.5,
            _ => 1.0,
        };
    }
    let pair = if a < b { (a, b) } else { (b, a) };
    match pair {
        ('J', 'g') | ('J', 'Z') => 0.35,
        ('J', 'S') | ('C', 'J') => 0.6,
        ('b', 'p')
        | ('d', 't')
        | ('g', 'k')
        | ('f', 'v')
        | ('s', 'z')
        | ('S', 'Z')
        | ('C', 'S')
        | ('c', 's')
        | ('C', 'c') => 0.4,
        ('h', 'k')
        | ('s', 't')
        | ('d', 'z')
        | ('m', 'n')
        | ('b', 'v')
        | ('S', 's')
        | ('C', 't') => 0.6,
        _ => 1.0,
    }
}

fn indel_cost(c: char) -> f32 {
    if is_vowel(c) {
        0.35
    } else if c == 'h' {
        0.4
    } else {
        1.0
    }
}

const STACK_CAP: usize = 64;

fn distance_slice(a: &[char], b: &[char]) -> f32 {
    if a == b {
        return 0.0;
    }
    let shortest = a.len().min(b.len()).min(5);
    let vowel_scale = 1.0 + (5 - shortest) as f32 * 0.2;
    let mut stack = [0.0f32; STACK_CAP + 1];
    let mut heap = Vec::new();
    let row: &mut [f32] = if b.len() <= STACK_CAP {
        &mut stack[..=b.len()]
    } else {
        heap.resize(b.len() + 1, 0.0);
        &mut heap
    };
    row[0] = 0.0;
    for j in 0..b.len() {
        row[j + 1] = row[j] + indel_cost(b[j]);
    }
    for &ai in a {
        let ai_cost = indel_cost(ai);
        let ai_vowel = is_vowel(ai);
        let mut diag = row[0];
        row[0] += ai_cost;
        for j in 0..b.len() {
            let bj = b[j];
            let prev_up = row[j + 1];
            let mut sub = sub_cost(ai, bj);
            if ai_vowel && is_vowel(bj) {
                sub *= vowel_scale;
            }
            let best = (diag + sub)
                .min(prev_up + ai_cost)
                .min(row[j] + indel_cost(bj));
            diag = prev_up;
            row[j + 1] = best;
        }
    }
    row[b.len()]
}

fn distance_ascii(a: &[u8], b: &[u8]) -> f32 {
    if a == b {
        return 0.0;
    }
    let shortest = a.len().min(b.len()).min(5);
    let vowel_scale = 1.0 + (5 - shortest) as f32 * 0.2;
    let mut stack = [0.0f32; STACK_CAP + 1];
    let mut heap = Vec::new();
    let row: &mut [f32] = if b.len() <= STACK_CAP {
        &mut stack[..=b.len()]
    } else {
        heap.resize(b.len() + 1, 0.0);
        &mut heap
    };
    row[0] = 0.0;
    for j in 0..b.len() {
        row[j + 1] = row[j] + indel_cost(b[j] as char);
    }
    for &ai_b in a {
        let ai = ai_b as char;
        let ai_cost = indel_cost(ai);
        let ai_vowel = is_vowel(ai);
        let mut diag = row[0];
        row[0] += ai_cost;
        for j in 0..b.len() {
            let bj = b[j] as char;
            let prev_up = row[j + 1];
            let mut sub = sub_cost(ai, bj);
            if ai_vowel && is_vowel(bj) {
                sub *= vowel_scale;
            }
            let best = (diag + sub)
                .min(prev_up + ai_cost)
                .min(row[j] + indel_cost(bj));
            diag = prev_up;
            row[j + 1] = best;
        }
    }
    row[b.len()]
}

pub fn distance(a: &str, b: &str) -> f32 {
    if a == b {
        return 0.0;
    }
    if a.is_ascii() && b.is_ascii() {
        return distance_ascii(a.as_bytes(), b.as_bytes());
    }
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    distance_slice(&a, &b)
}

pub fn similarity(a: &str, b: &str) -> f32 {
    let longest = if a.is_ascii() && b.is_ascii() {
        a.len().max(b.len())
    } else {
        a.chars().count().max(b.chars().count())
    };
    if longest == 0 {
        return 0.0;
    }
    (1.0 - distance(a, b) / longest as f32).max(0.0)
}

pub fn strict_similarity(a: &str, b: &str) -> f32 {
    let longest = if a.is_ascii() && b.is_ascii() {
        a.len().max(b.len())
    } else {
        a.chars().count().max(b.chars().count())
    };
    if longest == 0 {
        return 0.0;
    }
    1.0 - crate::intent::edit_distance(a, b) as f32 / longest as f32
}

pub fn strict_similarity_at_least(a: &str, b: &str, min_sim: f32) -> Option<f32> {
    let longest = if a.is_ascii() && b.is_ascii() {
        a.len().max(b.len())
    } else {
        a.chars().count().max(b.chars().count())
    };
    if longest == 0 {
        return (0.0 >= min_sim).then_some(0.0);
    }
    if min_sim <= 0.0 {
        return Some(1.0 - crate::intent::edit_distance(a, b) as f32 / longest as f32);
    }
    let max_d = (((1.0 - min_sim).max(0.0) * longest as f32).ceil() as usize).min(longest);
    let d = crate::intent::edit_distance_bounded(a, b, max_d)?;
    let sim = 1.0 - d as f32 / longest as f32;
    (sim >= min_sim).then_some(sim)
}
