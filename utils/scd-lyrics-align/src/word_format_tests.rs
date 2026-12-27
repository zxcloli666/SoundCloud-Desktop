use crate::tokenize::{Vocab, prepare_lyrics};
use crate::word_format::format_alignment;

#[test]
fn tail_guard_prevents_stranded_last_letter_from_stretching_across_pause() {
    let raw = "<s> 0\n  4\na 10\nb 11\nc 12\nd 13\n";
    let vocab = Vocab::parse_tokens_txt(raw, 0).unwrap();
    let prep = prepare_lyrics("abc\nd", &vocab);
    let line_frames = [50, 600];
    let first = [50, 54, 590, 600];
    let last = [51, 55, 591, 605];
    let out = format_alignment(&prep, &line_frames, &first, &last, 700, 20.0).unwrap();
    assert_eq!(out.lrc, "[00:01.00]abc\n[00:01.34]\n[00:12.00]d");
    let words = out.synced_words.as_deref().unwrap();
    assert_eq!(
        words,
        "[00:01.00]<00:01.00>abc<00:01.34>\n[00:01.34]\n[00:12.00]<00:12.00>d<00:12.34>"
    );
    assert_eq!(sc_lyrics::strip_word_tags(words), out.lrc);
}

#[test]
fn collapsed_line_falls_back_to_plain_while_good_lines_keep_words() {
    let raw = "<s> 0\n  4\na 10\nb 11\nc 12\nd 13\n";
    let vocab = Vocab::parse_tokens_txt(raw, 0).unwrap();
    let prep = prepare_lyrics("a b\nc d\na b", &vocab);
    let line_frames = [50, 200, 201];
    let first = [50, 65, 80, 200, 200, 200, 201, 215, 230];
    let last = [52, 65, 82, 200, 200, 200, 203, 215, 233];
    let out = format_alignment(&prep, &line_frames, &first, &last, 400, 20.0).unwrap();
    let words = out.synced_words.as_deref().unwrap();
    let rows: Vec<&str> = words.lines().collect();
    assert!(rows.contains(&"[00:01.00]<00:01.00>a <00:01.60>b<00:01.88>"));
    assert!(rows.contains(&"[00:04.00]c d"));
    assert!(rows.contains(&"[00:04.02]<00:04.02>a <00:04.60>b<00:04.90>"));
    assert_eq!(sc_lyrics::strip_word_tags(words), out.lrc);
}

#[test]
fn track_level_collapse_drops_synced_words_and_keeps_lrc() {
    let raw = "<s> 0\n  4\na 10\nb 11\n";
    let vocab = Vocab::parse_tokens_txt(raw, 0).unwrap();
    let prep = prepare_lyrics("a b\na b", &vocab);
    let line_frames = [50, 51];
    let first = [50, 50, 50, 51, 51, 51];
    let last = [50, 50, 50, 51, 51, 51];
    let out = format_alignment(&prep, &line_frames, &first, &last, 52, 20.0).unwrap();
    assert_eq!(out.lrc, "[00:01.00]a b\n[00:01.02]a b");
    assert_eq!(out.synced_words, None);
    assert!(out.word_collapsed_share > 0.45);
}

#[test]
fn last_word_cap_and_internal_gap_guard_prevent_stretching() {
    let raw = "<s> 0\n  4\na 10\nb 11\nc 12\nd 13\n";
    let vocab = Vocab::parse_tokens_txt(raw, 0).unwrap();
    let prep = prepare_lyrics("abcabc\nd", &vocab);
    let line_frames = [50, 900];
    let first = [50, 52, 54, 400, 402, 404, 900];
    let last = [51, 53, 55, 401, 403, 405, 905];
    let out = format_alignment(&prep, &line_frames, &first, &last, 1000, 20.0).unwrap();
    assert_eq!(out.lrc, "[00:01.00]abcabc\n[00:01.34]\n[00:18.00]d");

    let prep_long = prepare_lyrics("abcabc\nd", &vocab);
    let first_slow = [50, 70, 90, 110, 130, 150, 900];
    let last_slow = [69, 89, 109, 129, 149, 170, 905];
    let out_slow = format_alignment(
        &prep_long,
        &line_frames,
        &first_slow,
        &last_slow,
        1000,
        20.0,
    )
    .unwrap();
    assert_eq!(out_slow.lrc, "[00:01.00]abcabc\n[00:02.50]\n[00:18.00]d");
}
