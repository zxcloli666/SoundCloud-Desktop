use crate::text::render;

#[test]
fn fills_artist_and_title() {
    assert_eq!(
        render("{artist} - {title}", "M83", "Midnight City"),
        "M83 - Midnight City"
    );
    assert_eq!(
        render("note {title} ({artist})", "M83", "Midnight City"),
        "note Midnight City (M83)"
    );
}

#[test]
fn blank_template_falls_back_to_the_default() {
    assert_eq!(render("  ", "M83", "Midnight City"), "M83 - Midnight City");
    assert_eq!(render("", "M83", "Midnight City"), "M83 - Midnight City");
}

#[test]
fn escaped_n_becomes_a_line_break() {
    assert_eq!(
        render("{title}\\n{artist}", "M83", "Midnight City"),
        "Midnight City\nM83"
    );
}

#[test]
fn values_are_trimmed_and_unknown_braces_stay() {
    assert_eq!(render("{artist}|{year}", "  M83 ", "x"), "M83|{year}");
    assert_eq!(render("a\\b {", "x", "y"), "a\\b {");
}

#[test]
fn values_are_never_read_as_placeholders() {
    assert_eq!(render("{artist} - {title}", "{title}", "x"), "{title} - x");
    assert_eq!(render("{title}", "a", "one\\ntwo"), "one\\ntwo");
}

#[test]
fn multibyte_text_survives_untouched() {
    assert_eq!(
        render("『{artist}』 {title} \\n ♪", "Ёлка", "日本語 🎵"),
        "『Ёлка』 日本語 🎵 \n ♪"
    );
}
