use std::collections::HashMap;
use std::sync::LazyLock;

const MIN_PREFIX: usize = 3;
const MIN_COVERED: f64 = 0.6;

const LATIN: &str = "qwertyuiop[]asdfghjkl;'zxcvbnm,.`";
const CYRILLIC: &str = "йцукенгшщзхъфывапролджэячсмитьбюё";

static LAYOUT_SWAP: LazyLock<HashMap<char, char>> = LazyLock::new(|| {
    let mut map = HashMap::with_capacity(68);
    for (l, c) in LATIN.chars().zip(CYRILLIC.chars()) {
        map.insert(l, c);
        map.insert(c, l);
    }
    map
});

fn fold_char(ch: char) -> Option<char> {
    if ('\u{0300}'..='\u{036F}').contains(&ch) {
        return None;
    }
    let mapped = match ch {
        'ı' => 'i',
        'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' => 'a',
        'ç' => 'c',
        'è' | 'é' | 'ê' | 'ë' => 'e',
        'ì' | 'í' | 'î' | 'ï' => 'i',
        'ñ' => 'n',
        'ò' | 'ó' | 'ô' | 'õ' | 'ö' => 'o',
        'ù' | 'ú' | 'û' | 'ü' => 'u',
        'ý' | 'ÿ' => 'y',
        'ğ' => 'g',
        'ş' => 's',
        'ё' => 'е',
        'й' => 'и',
        other => other,
    };
    Some(mapped)
}

pub fn normalize(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for raw in text.chars() {
        for lower in raw.to_lowercase() {
            if let Some(folded) = fold_char(lower) {
                out.push(folded);
            }
        }
    }
    out
}

pub fn tokenize(text: &str) -> Vec<String> {
    let norm = normalize(text);
    let mut tokens = Vec::new();
    let mut current = String::new();
    for ch in norm.chars() {
        if ch.is_alphanumeric() {
            current.push(ch);
        } else if !current.is_empty() {
            tokens.push(std::mem::take(&mut current));
        }
    }
    if !current.is_empty() {
        tokens.push(current);
    }
    tokens
}

pub fn swap_layout(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for raw in text.chars() {
        for lower in raw.to_lowercase() {
            out.push(*LAYOUT_SWAP.get(&lower).unwrap_or(&lower));
        }
    }
    out
}

fn is_dense_script(chars: &[char]) -> bool {
    chars.iter().any(|&c| {
        ('\u{1100}'..='\u{11FF}').contains(&c)
            || ('\u{3040}'..='\u{30FF}').contains(&c)
            || ('\u{4E00}'..='\u{9FFF}').contains(&c)
            || ('\u{AC00}'..='\u{D7AF}').contains(&c)
    })
}

fn common_prefix(a: &[char], b: &[char]) -> usize {
    a.iter().zip(b.iter()).take_while(|(x, y)| x == y).count()
}

pub fn similarity(query: &str, word: &str) -> f64 {
    if query == word {
        return 1.0;
    }
    let q: Vec<char> = query.chars().collect();
    let w: Vec<char> = word.chars().collect();
    if q.is_empty() || w.is_empty() {
        return 0.0;
    }
    if q[0] == w[0] {
        if q.len() >= MIN_PREFIX && w.len() >= q.len() && w[..q.len()] == q[..] {
            return 0.85 + 0.1 * (q.len() as f64 / w.len() as f64);
        }
        let shared = common_prefix(&q, &w);
        let shortest = q.len().min(w.len());
        let longest = q.len().max(w.len());
        let covered = shared as f64 / longest as f64;
        if shared >= 2 && (shared as f64 / shortest as f64) >= 0.75 && covered >= MIN_COVERED {
            let min_shared = if is_dense_script(&q) { 2 } else { 4 };
            if shared >= min_shared {
                return 0.5 + 0.3 * covered;
            }
        }
    }
    typo(&q, &w)
}

fn typo(query: &[char], word: &[char]) -> f64 {
    let allowed = if query.len() >= 8 {
        2
    } else if query.len() >= 4 {
        1
    } else {
        0
    };
    if allowed == 0 || query.len().abs_diff(word.len()) > allowed {
        return 0.0;
    }
    let distance = edit_distance(query, word, allowed);
    if distance <= allowed {
        0.6 - 0.05 * (distance - 1) as f64
    } else {
        0.0
    }
}

fn edit_distance(a: &[char], b: &[char], limit: usize) -> usize {
    let width = b.len() + 1;
    let mut older = vec![0usize; width];
    let mut previous: Vec<usize> = (0..width).collect();
    let mut current = vec![0usize; width];

    for i in 1..=a.len() {
        current[0] = i;
        let mut best = i;
        let ai = a[i - 1];
        for j in 1..width {
            let bj = b[j - 1];
            let sub = previous[j - 1] + usize::from(ai != bj);
            let mut value = (previous[j] + 1).min(current[j - 1] + 1).min(sub);
            if i > 1 && j > 1 && ai == b[j - 2] && a[i - 2] == bj {
                value = value.min(older[j - 2] + 1);
            }
            current[j] = value;
            if value < best {
                best = value;
            }
        }
        if best > limit {
            return limit + 1;
        }
        std::mem::swap(&mut older, &mut previous);
        std::mem::swap(&mut previous, &mut current);
    }
    previous[width - 1]
}
