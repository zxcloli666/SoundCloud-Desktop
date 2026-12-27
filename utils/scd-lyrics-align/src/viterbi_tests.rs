use crate::tokenize::{PreparedLyrics, Vocab, prepare_lyrics};
use crate::viterbi::{ViterbiError, align_emissions, onset};

fn make_lp(frames: usize, prep: &PreparedLyrics, hits: &[(usize, usize)]) -> Vec<f32> {
    let stride = prep.unique_tokens.len() + 2;
    let mut lp = vec![-9.0f32; frames * stride];
    for t in 0..frames {
        lp[t * stride] = -0.1;
        lp[t * stride + stride - 1] = -9.0;
    }
    for &(frame, token_id) in hits {
        let col = prep
            .unique_tokens
            .iter()
            .position(|&u| u == token_id)
            .unwrap()
            + 1;
        lp[frame * stride] = -9.0;
        lp[frame * stride + col] = -0.1;
        lp[frame * stride + stride - 1] = -0.1;
    }
    lp
}

#[test]
fn aligns_lines_words_and_pause_markers() {
    let vocab = Vocab::MmsFa;
    let prep = prepare_lyrics("[Verse]\nда\nнет", &vocab);
    let id_of = |ch: char| "-aienoutsrmkldghybpwcvjzf'qx".find(ch).unwrap();
    let lp = make_lp(
        600,
        &prep,
        &[
            (100, id_of('d')),
            (101, id_of('a')),
            (400, id_of('n')),
            (401, id_of('e')),
            (402, id_of('t')),
        ],
    );
    let out = align_emissions(&prep, &lp, 20.0).unwrap();
    assert_eq!(out.lrc, "[00:02.00]да\n[00:02.26]\n[00:08.00]нет");
    let words = out.synced_words.as_deref().unwrap();
    assert_eq!(
        words,
        "[00:02.00]<00:02.00>да<00:02.26>\n[00:02.26]\n[00:08.00]<00:08.00>нет<00:08.28>"
    );
    assert_eq!(sc_lyrics::strip_word_tags(words), out.lrc);
}

#[test]
fn aligns_multi_word_line_with_punctuation_and_cjk() {
    let raw = "<s> 0\n  4\na 10\nb 11\nc 12\nd 13\n東 20\n京 21\n";
    let vocab = Vocab::parse_tokens_txt(raw, 0).unwrap();
    let prep = prepare_lyrics("(ab), cd!\n東京", &vocab);
    let lp = make_lp(
        500,
        &prep,
        &[
            (50, 10),
            (53, 11),
            (60, 4),
            (80, 12),
            (84, 13),
            (300, 20),
            (320, 21),
        ],
    );
    let out = align_emissions(&prep, &lp, 20.0).unwrap();
    let words = out.synced_words.as_deref().unwrap();
    assert_eq!(
        words,
        "[00:01.00]<00:01.00>(ab), <00:01.60>cd!<00:01.92>\n\
         [00:01.92]\n\
         [00:06.00]<00:06.00>東<00:06.40>京<00:06.64>"
    );
    assert_eq!(sc_lyrics::strip_word_tags(words), out.lrc);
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
