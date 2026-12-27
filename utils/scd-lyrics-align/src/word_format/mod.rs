mod render;

use sc_lyrics::{OWN_LYRICS_MAX_BYTES, OWN_WORDS_MAX_BYTES};

use crate::tokenize::{PreparedLine, PreparedLyrics};
use crate::viterbi::ViterbiError;

use render::{TimedLine, render_lines, tagged_line, to_cs};

const WORD_GAP_FRAMES: usize = 30;
const VOWEL_TAIL_MS: i64 = 220;
const MIN_WORD_MS: f64 = 80.0;
const PER_CHAR_MIN_MS: f64 = 40.0;
const MAX_MIN_WORD_MS: f64 = 350.0;
const MIN_LAST_CAP_MS: f64 = 1200.0;
const PER_CHAR_CAP_MS: f64 = 250.0;
const MAX_LAST_CAP_MS: f64 = 3000.0;
const COLLAPSED_WORD_CS: u64 = 4;
const LINE_MAX_WORD_COLLAPSE: f32 = 0.50;
const TRACK_MAX_WORD_COLLAPSE: f32 = 0.45;
const MIN_SINGLE_WORD_CS: u64 = 8;

pub struct FormattedAlign {
    pub lrc: String,
    pub synced_words: Option<String>,
    pub word_collapsed_share: f32,
}

pub fn format_alignment(
    prepared: &PreparedLyrics,
    line_frames: &[usize],
    first: &[usize],
    last: &[usize],
    frames: usize,
    frame_ms: f64,
) -> Result<FormattedAlign, ViterbiError> {
    let audio_end_ms = (frames as f64 * frame_ms).round() as i64;
    let mut timed = Vec::with_capacity(prepared.lines.len());
    let mut total_words = 0usize;
    let mut collapsed_words = 0usize;

    for (idx, (line, &start_frame)) in prepared.lines.iter().zip(line_frames).enumerate() {
        let start_ms = (start_frame as f64 * frame_ms).round() as i64;
        let next_ms = line_frames
            .get(idx + 1)
            .map_or(audio_end_ms, |&f| (f as f64 * frame_ms).round() as i64)
            .max(start_ms);
        let (built, line_words, line_collapsed) =
            build_line(line, start_ms, next_ms, first, last, frame_ms);
        total_words += line_words;
        collapsed_words += line_collapsed;
        timed.push(built);
    }

    let word_collapsed_share = if total_words > 0 {
        collapsed_words as f32 / total_words as f32
    } else {
        0.0
    };

    let lrc = render_lines(&timed, |line| line.text.to_owned());
    if lrc.len() > OWN_LYRICS_MAX_BYTES {
        return Err(ViterbiError::OutputTooLarge);
    }

    let any_tagged = timed.iter().any(|line| line.word_tags.is_some());
    let synced_words = if any_tagged && word_collapsed_share <= TRACK_MAX_WORD_COLLAPSE {
        let words = render_lines(&timed, tagged_line);
        (words.len() <= OWN_WORDS_MAX_BYTES).then_some(words)
    } else {
        None
    };

    Ok(FormattedAlign {
        lrc,
        synced_words,
        word_collapsed_share,
    })
}

fn build_line<'a>(
    line: &'a PreparedLine,
    start_ms: i64,
    next_ms: i64,
    first: &[usize],
    last: &[usize],
    frame_ms: f64,
) -> (TimedLine<'a>, usize, usize) {
    let start_cs = to_cs(start_ms);
    let next_cs = to_cs(next_ms).max(start_cs);
    if line.words.is_empty() {
        return (
            TimedLine {
                text: &line.text,
                start_cs,
                end_cs: start_cs,
                word_tags: None,
            },
            0,
            0,
        );
    }

    let (raw_starts, last_start_ms, last_end_ms) =
        collect_word_bounds(line, start_ms, next_ms, first, last, frame_ms);
    let end_cs = compute_end_cs(line, start_cs, next_cs, next_ms, last_start_ms, last_end_ms);
    let word_cs = monotone_word_cs(&raw_starts, start_cs, end_cs);
    let collapsed = word_cs
        .iter()
        .enumerate()
        .filter(|&(i, &cs)| {
            let stop = word_cs.get(i + 1).copied().unwrap_or(end_cs);
            stop.saturating_sub(cs) < COLLAPSED_WORD_CS
        })
        .count();

    let count = word_cs.len();
    let keep_tags = if count == 1 {
        end_cs > start_cs
    } else {
        end_cs > start_cs + 3 && (collapsed as f32 / count as f32) <= LINE_MAX_WORD_COLLAPSE
    };
    let word_tags = keep_tags.then(|| build_tags(line, &word_cs)).flatten();

    (
        TimedLine {
            text: &line.text,
            start_cs,
            end_cs,
            word_tags,
        },
        count,
        collapsed,
    )
}

fn collect_word_bounds(
    line: &PreparedLine,
    start_ms: i64,
    next_ms: i64,
    first: &[usize],
    last: &[usize],
    frame_ms: f64,
) -> (Vec<i64>, i64, i64) {
    let mut raw_starts = Vec::with_capacity(line.words.len());
    let mut last_start_ms = start_ms;
    let mut last_end_ms = start_ms;
    for (idx, word) in line.words.iter().enumerate() {
        let f_slice = &first[word.tok_offset..word.tok_offset + word.tok_len];
        let l_slice = &last[word.tok_offset..word.tok_offset + word.tok_len];
        let onset_idx = word_onset_idx(f_slice);
        let start_frame = f_slice.get(onset_idx).copied().unwrap_or(0);
        let end_frame = word_tail(f_slice, l_slice, onset_idx);
        let w_start = if idx == 0 {
            start_ms
        } else {
            ((start_frame as f64 * frame_ms).round() as i64)
                .max(start_ms)
                .min(next_ms)
        };
        raw_starts.push(w_start);
        if idx + 1 == line.words.len() {
            last_start_ms = w_start;
            last_end_ms = (((end_frame + 1) as f64) * frame_ms).round() as i64;
        }
    }
    (raw_starts, last_start_ms, last_end_ms)
}

fn compute_end_cs(
    line: &PreparedLine,
    start_cs: u64,
    next_cs: u64,
    next_ms: i64,
    last_start_ms: i64,
    last_end_ms: i64,
) -> u64 {
    let last_word = line.words[line.words.len() - 1];
    let last_chars = line.text[last_word.byte_start..last_word.byte_end]
        .chars()
        .count();
    let min_dur = (last_chars as f64 * PER_CHAR_MIN_MS).clamp(MIN_WORD_MS, MAX_MIN_WORD_MS) as i64;
    let cap_dur =
        (last_chars as f64 * PER_CHAR_CAP_MS).clamp(MIN_LAST_CAP_MS, MAX_LAST_CAP_MS) as i64;
    let ctc_span = (last_end_ms - last_start_ms).max(0);
    let est_dur = (ctc_span + VOWEL_TAIL_MS).max(min_dur).min(cap_dur);
    let end_ms = (last_start_ms + est_dur).max(last_start_ms).min(next_ms);
    let mut end_cs = to_cs(end_ms).max(start_cs).min(next_cs);
    if line.words.len() == 1 && end_cs <= start_cs {
        end_cs = (start_cs + MIN_SINGLE_WORD_CS).min(next_cs);
    }
    end_cs
}

fn monotone_word_cs(raw_starts: &[i64], start_cs: u64, end_cs: u64) -> Vec<u64> {
    let mut word_cs = Vec::with_capacity(raw_starts.len());
    for (idx, &ms) in raw_starts.iter().enumerate() {
        let cs = if idx == 0 {
            start_cs
        } else {
            let prev = word_cs[idx - 1];
            let candidate = to_cs(ms).max(prev);
            if candidate == prev && prev < end_cs {
                prev + 1
            } else {
                candidate.min(end_cs)
            }
        };
        word_cs.push(cs);
    }
    word_cs
}

fn build_tags(line: &PreparedLine, word_cs: &[u64]) -> Option<Vec<(usize, u64)>> {
    let mut tags: Vec<(usize, u64)> = Vec::with_capacity(word_cs.len());
    for (idx, (word, &cs)) in line.words.iter().zip(word_cs).enumerate() {
        let offset = if idx == 0 { 0 } else { word.byte_start };
        if idx > 0 && offset <= tags[idx - 1].0 {
            return None;
        }
        tags.push((offset, cs));
    }
    tags.last()
        .is_some_and(|&(off, _)| off < line.text.len())
        .then_some(tags)
}

fn word_onset_idx(first: &[usize]) -> usize {
    let head = &first[..first.len().saturating_sub(1).min(3)];
    head.windows(2)
        .rposition(|w| w[1].saturating_sub(w[0]) > WORD_GAP_FRAMES)
        .map_or(0, |i| i + 1)
}

fn word_tail(first: &[usize], last: &[usize], onset_idx: usize) -> usize {
    if last.is_empty() {
        return 0;
    }
    for i in (onset_idx + 1)..first.len() {
        if first[i].saturating_sub(last[i - 1]) > WORD_GAP_FRAMES {
            return last[i - 1];
        }
    }
    last[last.len() - 1]
}
