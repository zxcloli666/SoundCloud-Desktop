mod normalize;
mod segment;
#[cfg(test)]
mod tests;

use std::collections::HashMap;
use std::fs;
use std::path::Path;

use crate::manifest::ModelProfile;

use normalize::{
    has_cyrillic, is_section_header, strip_inline_word_tags, strip_leading_timestamps,
    tokenize_mms_word, tokenize_native_word,
};
use segment::segment_display_words;

#[derive(Debug, Clone)]
pub enum Vocab {
    MmsFa,
    Native {
        tokens: HashMap<String, usize>,
        max_chars: usize,
        blank_id: usize,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PreparedWord {
    pub byte_start: usize,
    pub byte_end: usize,
    pub tok_offset: usize,
    pub tok_len: usize,
}

#[derive(Debug, Clone)]
pub struct PreparedLine {
    pub text: String,
    pub offset: usize,
    pub len: usize,
    pub words: Vec<PreparedWord>,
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

    fn space_id(&self) -> Option<usize> {
        match self {
            Self::MmsFa => None,
            Self::Native { tokens, .. } => tokens.get(" ").copied(),
        }
    }

    fn tokenize_word(&self, word: &str, cyrillic: bool) -> Vec<usize> {
        match self {
            Self::MmsFa => tokenize_mms_word(word, cyrillic),
            Self::Native {
                tokens, max_chars, ..
            } => tokenize_native_word(word, cyrillic, tokens, *max_chars),
        }
    }
}

pub fn prepare_lyrics(text: &str, vocab: &Vocab) -> PreparedLyrics {
    let mut lines = Vec::new();
    let mut raw_want = Vec::new();
    let mut breaks = vec![true];
    let skip_brackets = matches!(vocab, Vocab::MmsFa);
    let space_id = vocab.space_id();

    for raw in text.lines() {
        let trimmed = raw.trim();
        if trimmed.is_empty() || is_section_header(trimmed) {
            continue;
        }
        let no_lrc = strip_leading_timestamps(trimmed);
        let stripped = strip_inline_word_tags(no_lrc);
        let display = stripped.trim();
        if display.is_empty() || is_section_header(display) {
            continue;
        }
        let cyrillic = has_cyrillic(display);
        let line_offset = raw_want.len();
        let mut line_tokens = Vec::new();
        let mut words = Vec::new();

        for seg in segment_display_words(display, skip_brackets) {
            let ids = vocab.tokenize_word(&display[seg.byte_start..seg.byte_end], cyrillic);
            if ids.is_empty() {
                continue;
            }
            if !line_tokens.is_empty()
                && seg.needs_leading_space
                && let Some(sp) = space_id
            {
                line_tokens.push(sp);
            }
            let tok_offset = line_offset + line_tokens.len();
            let tok_len = ids.len();
            line_tokens.extend(ids);
            words.push(PreparedWord {
                byte_start: seg.byte_start,
                byte_end: seg.byte_end,
                tok_offset,
                tok_len,
            });
        }

        if line_tokens.is_empty() {
            continue;
        }
        lines.push(PreparedLine {
            text: display.to_owned(),
            offset: line_offset,
            len: line_tokens.len(),
            words,
        });
        breaks.extend((1..=line_tokens.len()).map(|i| i == line_tokens.len()));
        raw_want.extend(line_tokens);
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
