use super::normalize::tokenize_mms;
use super::{Vocab, prepare_lyrics};

#[test]
fn mms_handles_uppercase_cyrillic_ukrainian_and_diacritics() {
    let vocab = Vocab::MmsFa;
    let ru = prepare_lyrics(
        "[Verse 1]\n[00:10.00] ПРИВЕТ 2\nЇжак [x2]\nété über aşk",
        &vocab,
    );
    assert_eq!(ru.lines.len(), 3);
    assert_eq!(ru.lines[0].text, "ПРИВЕТ 2");
    assert_eq!(ru.lines[0].words.len(), 2);
    assert_eq!(ru.lines[1].text, "Їжак [x2]");
    assert_eq!(ru.lines[1].words.len(), 1);
    assert_eq!(ru.lines[2].text, "été über aşk");
    assert_eq!(ru.lines[2].words.len(), 3);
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
    assert_eq!(prep.lines[0].words.len(), 4);
    assert_eq!(prep.unique_tokens, vec![10, 11, 4, 3270, 14, 15, 16, 17]);
    assert_eq!(prep.compact_want, vec![1, 2, 3, 4, 3, 5, 6, 3, 7, 8]);
}

#[test]
fn segments_cjk_kana_hyphens_and_strips_word_tags() {
    let raw = "<s> 0\n  4\n東 10\n京 11\nき 12\nょ 13\nう 14\nl 15\na 16\nt 17\no 18\n";
    let vocab = Vocab::parse_tokens_txt(raw, 0).unwrap();
    let prep = prepare_lyrics(
        "[00:01.00]<00:01.00>東京きょう <00:02.00>la-la<00:03.00>",
        &vocab,
    );
    assert_eq!(prep.lines.len(), 1);
    let line = &prep.lines[0];
    assert_eq!(line.text, "東京きょう la-la");
    let texts: Vec<&str> = line
        .words
        .iter()
        .map(|w| &line.text[w.byte_start..w.byte_end])
        .collect();
    assert_eq!(texts, vec!["東", "京", "きょ", "う", "la", "la"]);
    assert_eq!(
        prep.compact_want
            .iter()
            .filter(|&&c| prep.unique_tokens[c - 1] == 4)
            .count(),
        2
    );

    let colon = prepare_lyrics("[01:10:50]<01:10:50>la<01:11:00>", &vocab);
    assert_eq!(colon.lines.len(), 1);
    assert_eq!(colon.lines[0].text, "la");
}
