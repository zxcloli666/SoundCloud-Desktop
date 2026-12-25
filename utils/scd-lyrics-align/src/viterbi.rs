use sc_lyrics::OWN_LYRICS_MAX_BYTES;

use crate::tokenize::PreparedLyrics;
use crate::types::LyricsAlignErrorKind;

const ADLIB_PENALTY: f32 = 2.0;
const ONSET_GAP_FRAMES: usize = 40;
const MAX_VITERBI_CELLS: usize = 128 * 1024 * 1024;
const MIN_HARD_AVG_LOG_PROB: f32 = -5.2;
const MIN_SOFT_AVG_LOG_PROB: f32 = -4.8;
const SOFT_COLLAPSED_SHARE: f32 = 0.25;
const MAX_COLLAPSED_SHARE: f32 = 0.50;
const COLLAPSE_FRAME_GAP: usize = 3;

#[derive(Debug, Clone)]
pub struct AlignOutput {
    pub lrc: String,
    pub avg_log_prob: f32,
    pub collapsed_share: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViterbiError {
    NoLyrics,
    TooLong,
    LowConfidence,
    OutputTooLarge,
}

impl ViterbiError {
    pub fn into_kind(self) -> LyricsAlignErrorKind {
        match self {
            Self::NoLyrics => LyricsAlignErrorKind::NoPlainLyrics,
            Self::TooLong => LyricsAlignErrorKind::TrackTooLong,
            Self::LowConfidence => LyricsAlignErrorKind::LowConfidence,
            Self::OutputTooLarge => LyricsAlignErrorKind::SaveFailed,
        }
    }
}

pub fn align_emissions(
    prepared: &PreparedLyrics,
    compact_lp: &[f32],
    frame_ms: f64,
) -> Result<AlignOutput, ViterbiError> {
    let stride = prepared.unique_tokens.len() + 2;
    if prepared.lines.is_empty() || prepared.compact_want.is_empty() {
        return Err(ViterbiError::NoLyrics);
    }
    let frames = compact_lp.len() / stride;
    let states = prepared.compact_want.len() * 2 + 1;
    if frames < prepared.compact_want.len() * 2 {
        return Err(ViterbiError::LowConfidence);
    }
    if frames.saturating_mul(states) > MAX_VITERBI_CELLS {
        return Err(ViterbiError::TooLong);
    }

    let mut score = vec![f32::NEG_INFINITY; states];
    let mut next = vec![f32::NEG_INFINITY; states];
    let mut back = vec![0u8; frames * states];
    let any_col = stride - 1;

    for t in 0..frames {
        let row = &compact_lp[t * stride..(t + 1) * stride];
        let any = row[any_col] - ADLIB_PENALTY;
        next.fill(f32::NEG_INFINITY);
        for s in 0..states {
            let (mut best, mut step) = if t == 0 {
                (if s < 2 { 0.0 } else { f32::NEG_INFINITY }, 0u8)
            } else {
                (score[s], 0u8)
            };
            if t > 0 && s >= 1 && score[s - 1] > best {
                best = score[s - 1];
                step = 1;
            }
            if t > 0
                && s >= 2
                && s % 2 == 1
                && prepared.compact_want[s / 2] != prepared.compact_want[s / 2 - 1]
                && score[s - 2] > best
            {
                best = score[s - 2];
                step = 2;
            }
            let emit = if s % 2 == 1 {
                row[prepared.compact_want[s / 2]]
            } else if prepared.breaks[s / 2] {
                row[0].max(any)
            } else {
                row[0]
            };
            next[s] = best + emit;
            back[t * states + s] = step;
        }
        std::mem::swap(&mut score, &mut next);
    }

    let (mut s, final_score) = if score[states - 1] > score[states - 2] {
        (states - 1, score[states - 1])
    } else {
        (states - 2, score[states - 2])
    };
    if !final_score.is_finite() {
        return Err(ViterbiError::LowConfidence);
    }

    let mut first = vec![usize::MAX; prepared.compact_want.len()];
    let mut token_log_prob_sum = 0.0f64;
    let mut token_frames = 0usize;
    for t in (0..frames).rev() {
        if s % 2 == 1 {
            let tok_idx = s / 2;
            first[tok_idx] = t;
            let row = &compact_lp[t * stride..(t + 1) * stride];
            token_log_prob_sum += f64::from(row[prepared.compact_want[tok_idx]]);
            token_frames += 1;
        }
        let step = back[t * states + s] as usize;
        s = s.saturating_sub(step);
    }
    if token_frames == 0 || first.contains(&usize::MAX) {
        return Err(ViterbiError::LowConfidence);
    }

    let avg_log_prob = (token_log_prob_sum / token_frames as f64) as f32;
    if !avg_log_prob.is_finite() || avg_log_prob < MIN_HARD_AVG_LOG_PROB {
        return Err(ViterbiError::LowConfidence);
    }

    let mut line_frames = Vec::with_capacity(prepared.lines.len());
    let mut prev_frame = 0usize;
    for line in &prepared.lines {
        let slice = &first[line.offset..line.offset + line.len];
        let raw_start = onset(slice);
        let start = raw_start.max(prev_frame);
        prev_frame = start;
        line_frames.push(start);
    }

    let collapsed = line_frames
        .windows(2)
        .filter(|w| w[1].saturating_sub(w[0]) <= COLLAPSE_FRAME_GAP)
        .count();
    let collapsed_share = if line_frames.len() >= 4 {
        collapsed as f32 / (line_frames.len() - 1) as f32
    } else {
        0.0
    };
    if collapsed_share > MAX_COLLAPSED_SHARE
        || (avg_log_prob < MIN_SOFT_AVG_LOG_PROB && collapsed_share >= SOFT_COLLAPSED_SHARE)
    {
        return Err(ViterbiError::LowConfidence);
    }

    let mut lrc = String::new();
    for (line, &frame) in prepared.lines.iter().zip(&line_frames) {
        let cs = ((frame as f64 * frame_ms) / 10.0).round() as u64;
        let minutes = cs / 6000;
        let seconds = (cs / 100) % 60;
        let centis = cs % 100;
        lrc.push_str(&format!(
            "[{minutes:02}:{seconds:02}.{centis:02}]{}\n",
            line.text
        ));
    }
    if lrc.len() > OWN_LYRICS_MAX_BYTES {
        return Err(ViterbiError::OutputTooLarge);
    }
    Ok(AlignOutput {
        lrc,
        avg_log_prob,
        collapsed_share,
    })
}

fn onset(frames: &[usize]) -> usize {
    if frames.is_empty() {
        return 0;
    }
    let head = &frames[..frames.len().min(5)];
    let gap = head
        .windows(2)
        .rposition(|w| w[1].saturating_sub(w[0]) > ONSET_GAP_FRAMES);
    head[gap.map_or(0, |i| i + 1)]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tokenize::{Vocab, prepare_lyrics};

    #[test]
    fn aligns_lines_and_formats_lrc() {
        let vocab = Vocab::MmsFa;
        let prep = prepare_lyrics("[Verse]\nда\nнет", &vocab);
        let stride = prep.unique_tokens.len() + 2;
        let mut lp = vec![-9.0f32; 600 * stride];
        for t in 0..600 {
            lp[t * stride] = -0.1;
            lp[t * stride + stride - 1] = -9.0;
        }
        let col_of = |ch: char| {
            let id = "-aienoutsrmkldghybpwcvjzf'qx".find(ch).unwrap();
            prep.unique_tokens.iter().position(|&u| u == id).unwrap() + 1
        };
        for (frame, ch) in [(100, 'd'), (101, 'a'), (400, 'n'), (401, 'e'), (402, 't')] {
            lp[frame * stride] = -9.0;
            lp[frame * stride + col_of(ch)] = -0.1;
            lp[frame * stride + stride - 1] = -0.1;
        }
        let out = align_emissions(&prep, &lp, 20.0).unwrap();
        assert_eq!(out.lrc, "[00:02.00]да\n[00:08.00]нет\n");
    }

    #[test]
    fn rejects_silence_low_confidence() {
        let vocab = Vocab::MmsFa;
        let prep = prepare_lyrics("hello world\nsecond line", &vocab);
        let stride = prep.unique_tokens.len() + 2;
        let mut lp = vec![-18.0f32; 400 * stride];
        for t in 0..400 {
            lp[t * stride] = -0.01;
            lp[t * stride + stride - 1] = -18.0;
        }
        let err = align_emissions(&prep, &lp, 20.0).unwrap_err();
        assert_eq!(err, ViterbiError::LowConfidence);
    }

    #[test]
    fn onset_skips_stranded_letter_without_underflow() {
        assert_eq!(onset(&[10, 500, 503, 506, 509, 512]), 500);
        assert_eq!(onset(&[100, 104, 109, 115, 120]), 100);
        assert_eq!(onset(&[50, 10, 12]), 50);
    }
}
