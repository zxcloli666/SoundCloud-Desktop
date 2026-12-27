#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DisplayWord {
    pub byte_start: usize,
    pub byte_end: usize,
    pub needs_leading_space: bool,
}

pub fn segment_display_words(display: &str, skip_brackets: bool) -> Vec<DisplayWord> {
    let chars: Vec<(usize, char)> = display.char_indices().collect();
    let mut out = Vec::new();
    let mut i = 0usize;
    let mut bracket_depth = 0usize;
    let mut had_separator = false;

    while i < chars.len() {
        let (byte_start, ch) = chars[i];
        if skip_brackets {
            if ch == '[' {
                bracket_depth += 1;
                had_separator = true;
                i += 1;
                continue;
            }
            if ch == ']' {
                bracket_depth = bracket_depth.saturating_sub(1);
                had_separator = true;
                i += 1;
                continue;
            }
            if bracket_depth > 0 {
                had_separator = true;
                i += 1;
                continue;
            }
        }

        if is_unspaced_unit(ch) {
            let mut j = i + 1;
            while j < chars.len()
                && (is_small_kana_or_prolong(chars[j].1) || is_combining_mark(chars[j].1))
            {
                j += 1;
            }
            let byte_end = end_byte(&chars, j, display.len());
            out.push(DisplayWord {
                byte_start,
                byte_end,
                needs_leading_space: had_separator,
            });
            had_separator = false;
            i = j;
            continue;
        }

        if ch.is_alphanumeric() {
            let mut j = i + 1;
            while j < chars.len() {
                let next = chars[j].1;
                let keep = (next.is_alphanumeric() && !is_unspaced_unit(next))
                    || is_combining_mark(next)
                    || (is_apostrophe(next)
                        && j + 1 < chars.len()
                        && chars[j + 1].1.is_alphanumeric()
                        && !is_unspaced_unit(chars[j + 1].1));
                if keep {
                    j += 1;
                } else {
                    break;
                }
            }
            let byte_end = end_byte(&chars, j, display.len());
            out.push(DisplayWord {
                byte_start,
                byte_end,
                needs_leading_space: had_separator,
            });
            had_separator = false;
            i = j;
            continue;
        }

        had_separator = true;
        i += 1;
    }

    out
}

fn end_byte(chars: &[(usize, char)], next_idx: usize, total_len: usize) -> usize {
    chars.get(next_idx).map_or(total_len, |&(b, _)| b)
}

fn is_apostrophe(ch: char) -> bool {
    ch == '\'' || ch == '\u{2019}'
}

fn is_cjk_ideograph(ch: char) -> bool {
    let cp = ch as u32;
    (0x3400..=0x4DBF).contains(&cp)
        || (0x4E00..=0x9FFF).contains(&cp)
        || (0xF900..=0xFAFF).contains(&cp)
        || (0x20000..=0x2FA1F).contains(&cp)
}

fn is_kana(ch: char) -> bool {
    let cp = ch as u32;
    (0x3040..=0x309F).contains(&cp)
        || (0x30A0..=0x30FF).contains(&cp)
        || (0x31F0..=0x31FF).contains(&cp)
        || (0xFF66..=0xFF9F).contains(&cp)
}

fn is_small_kana_or_prolong(ch: char) -> bool {
    matches!(
        ch,
        'ぁ' | 'ぃ'
            | 'ぅ'
            | 'ぇ'
            | 'ぉ'
            | 'っ'
            | 'ゃ'
            | 'ゅ'
            | 'ょ'
            | 'ゎ'
            | 'ァ'
            | 'ィ'
            | 'ゥ'
            | 'ェ'
            | 'ォ'
            | 'ッ'
            | 'ャ'
            | 'ュ'
            | 'ョ'
            | 'ヮ'
            | 'ヵ'
            | 'ヶ'
            | 'ー'
            | 'ﾞ'
            | 'ﾟ'
            | '゛'
            | '゜'
    )
}

fn is_unspaced_unit(ch: char) -> bool {
    is_cjk_ideograph(ch) || is_kana(ch)
}

fn is_combining_mark(ch: char) -> bool {
    let cp = ch as u32;
    (0x0300..=0x036F).contains(&cp)
        || (0x0483..=0x0489).contains(&cp)
        || (0x0591..=0x05C7).contains(&cp)
        || (0x0610..=0x061A).contains(&cp)
        || (0x064B..=0x065F).contains(&cp)
        || cp == 0x0670
        || (0x0900..=0x0903).contains(&cp)
        || (0x093A..=0x094F).contains(&cp)
        || (0x0951..=0x0963).contains(&cp)
        || cp == 0x0E31
        || (0x0E34..=0x0E3A).contains(&cp)
        || (0x0E47..=0x0E4E).contains(&cp)
        || cp == 0x0EB1
        || (0x0EB4..=0x0EBC).contains(&cp)
        || (0x0EC8..=0x0ECD).contains(&cp)
        || (0x102B..=0x103E).contains(&cp)
        || (0x17B4..=0x17D3).contains(&cp)
        || (0x3099..=0x309A).contains(&cp)
}
