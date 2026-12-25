mod normalize;

use std::collections::HashMap;
use std::fs;
use std::path::Path;

use crate::manifest::ModelProfile;

use normalize::{
    is_section_header, strip_inline_brackets, strip_leading_timestamps, tokenize_mms,
    tokenize_native,
};

#[derive(Debug, Clone)]
pub enum Vocab {
    MmsFa,
    Native {
        tokens: HashMap<String, usize>,
        max_chars: usize,
        blank_id: usize,
    },
}

#[derive(Debug, Clone)]
pub struct PreparedLine {
    pub text: String,
    pub offset: usize,
    pub len: usize,
}

#[derive(Debug, Clone)]
pub struct PreparedLyrics {
    pub lines: Vec<PreparedLine>,
    pub compact_want: Vec<usize>,
    pub unique_tokens: Vec<usize>,
    pub breaks: Vec<bool>,
    pub blank_id: usize,
}

impl Vocab {
    pub fn load(
        profile: ModelProfile,
        tokens_path: Option<&Path>,
        blank_id: usize,
    ) -> Result<Self, String> {
        match profile {
            ModelProfile::MmsFa => Ok(Self::MmsFa),
            ModelProfile::OmniAsrCtc => {
                let path = tokens_path.ok_or_else(|| "tokens.txt path missing".to_owned())?;
                let raw = fs::read_to_string(path).map_err(|e| format!("read tokens: {e}"))?;
                Self::parse_tokens_txt(&raw, blank_id)
            }
        }
    }

    pub fn parse_tokens_txt(raw: &str, blank_id: usize) -> Result<Self, String> {
        let mut tokens = HashMap::new();
        let mut max_chars = 1usize;
        for line in raw.lines() {
            let clean = line.trim_end_matches(['\r', '\n']);
            if clean.is_empty() {
                continue;
            }
            let Some((piece, id_str)) = clean.rsplit_once(' ') else {
                continue;
            };
            let Ok(id) = id_str.trim().parse::<usize>() else {
                continue;
            };
            if id == blank_id || (piece.starts_with('<') && piece.ends_with('>')) {
                continue;
            }
            let key = if piece == " " {
                " ".to_owned()
            } else {
                piece.trim_start_matches('\u{2581}').to_owned()
            };
            if key.is_empty() {
                continue;
            }
            max_chars = max_chars.max(key.chars().count());
            tokens.entry(key).or_insert(id);
        }
        if tokens.is_empty() {
            return Err("tokens.txt contains no usable tokens".to_owned());
        }
        Ok(Self::Native {
            tokens,
            max_chars,
            blank_id,
        })
    }

    pub fn blank_id(&self) -> usize {
        match self {
            Self::MmsFa => 0,
            Self::Native { blank_id, .. } => *blank_id,
        }
    }

    pub fn tokenize_line(&self, line: &str) -> Vec<usize> {
        match self {
            Self::MmsFa => tokenize_mms(line),
            Self::Native {
                tokens, max_chars, ..
            } => tokenize_native(line, tokens, *max_chars),
        }
    }
}

pub fn prepare_lyrics(text: &str, vocab: &Vocab) -> PreparedLyrics {
    let mut lines = Vec::new();
    let mut raw_want = Vec::new();
    let mut breaks = vec![true];
    for raw in text.lines() {
        let trimmed = raw.trim();
        if trimmed.is_empty() || is_section_header(trimmed) {
            continue;
        }
        let display = strip_leading_timestamps(trimmed);
        if display.is_empty() || is_section_header(display) {
            continue;
        }
        let align_text = match vocab {
            Vocab::MmsFa => strip_inline_brackets(display),
            Vocab::Native { .. } => display.to_owned(),
        };
        let ids = vocab.tokenize_line(&align_text);
        if ids.is_empty() {
            continue;
        }
        lines.push(PreparedLine {
            text: display.to_owned(),
            offset: raw_want.len(),
            len: ids.len(),
        });
        breaks.extend((1..=ids.len()).map(|i| i == ids.len()));
        raw_want.extend(ids);
    }
    let mut unique_tokens = Vec::new();
    let mut index_map = HashMap::new();
    let mut compact_want = Vec::with_capacity(raw_want.len());
    for id in raw_want {
        let col = *index_map.entry(id).or_insert_with(|| {
            unique_tokens.push(id);
            unique_tokens.len()
        });
        compact_want.push(col);
    }
    PreparedLyrics {
        lines,
        compact_want,
        unique_tokens,
        breaks,
        blank_id: vocab.blank_id(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mms_handles_uppercase_cyrillic_ukrainian_and_diacritics() {
        let vocab = Vocab::MmsFa;
        let ru = prepare_lyrics(
            "[Verse 1]\n[00:10.00] ПРИВЕТ 2\nЇжак [x2]\nété über aşk",
            &vocab,
        );
        assert_eq!(ru.lines.len(), 3);
        assert_eq!(ru.lines[0].text, "ПРИВЕТ 2");
        assert_eq!(ru.lines[1].text, "Їжак [x2]");
        assert_eq!(ru.lines[2].text, "été über aşk");
        assert!(ru.compact_want.len() > 15);

        let ru_digits = tokenize_mms("СЛОВО 2");
        let expected_dva = tokenize_mms("слово два");
        assert_eq!(ru_digits, expected_dva);

        let french = tokenize_mms("été über aşk");
        assert_eq!(french, tokenize_mms("ete uber ask"));
    }

    #[test]
    fn native_vocab_preserves_case_space_token_and_multilingual_scripts() {
        let raw = "<s> 0\n<pad> 1\n  4\nR 5\nпри 10\nвет 11\nr 3270\n한 14\n글 15\nا 16\nل 17\n";
        let vocab = Vocab::parse_tokens_txt(raw, 0).unwrap();
        let prep = prepare_lyrics("[Chorus]\nПривет R 한글 ال", &vocab);
        assert_eq!(prep.lines.len(), 1);
        assert_eq!(prep.unique_tokens, vec![10, 11, 4, 3270, 14, 15, 16, 17]);
        assert_eq!(prep.compact_want, vec![1, 2, 3, 4, 3, 5, 6, 3, 7, 8]);
    }
}
