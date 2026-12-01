use crate::text::{cut, fit, large_artwork, name, track_url};

#[test]
fn cuts_by_utf16_units_without_splitting_a_char() {
    let long = "ж".repeat(200);
    assert_eq!(cut(&long).chars().count(), 128);
    let emoji = "🎵".repeat(100);
    let cut = cut(&emoji);
    assert_eq!(cut.chars().count(), 64);
    assert!(cut.encode_utf16().count() <= 128);
}

#[test]
fn short_text_is_padded_to_two_chars_and_blank_is_dropped() {
    assert_eq!(fit("x").as_deref(), Some("x\u{200b}"));
    assert_eq!(fit("  ").as_deref(), None);
    assert_eq!(fit(" ab ").as_deref(), Some("ab"));
}

#[test]
fn header_name_needs_two_real_chars() {
    assert_eq!(name("x"), None);
    assert_eq!(name(" "), None);
    assert_eq!(name("ab").as_deref(), Some("ab"));
    assert_eq!(name(&"я".repeat(300)).map(|n| n.chars().count()), Some(128));
}

#[test]
fn track_url_drops_query_and_too_long_links() {
    assert_eq!(
        track_url("https://soundcloud.com/a/b?in=c").as_deref(),
        Some("https://soundcloud.com/a/b")
    );
    assert_eq!(track_url(&format!("https://x/{}", "a".repeat(600))), None);
    assert_eq!(track_url("?only=query"), None);
}

#[test]
fn artwork_is_asked_in_500px() {
    assert_eq!(
        large_artwork("https://i1.sndcdn.com/artworks-abc-large.jpg"),
        "https://i1.sndcdn.com/artworks-abc-t500x500.jpg"
    );
    assert_eq!(large_artwork("https://x/cover.jpg"), "https://x/cover.jpg");
    assert_eq!(large_artwork("nodots"), "nodots");
}
