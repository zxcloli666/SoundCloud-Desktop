use std::sync::Arc;

use crate::sentinel::{
    ALIVE_FRESH_MS, Sentinel, SentinelEntry, crashed_theme, parse_sentinel, sentinel_text,
};

const ID: &str = "bonbon";
const HASH: &str = "9f2c41";
const PAGE: &str = "a1b2c3d4e5f6";
const OLD_PAGE: &str = "bonbon 9f2c41 a1b2c3";
const NEW_PAGE: &str = "bonbon 9f2c41 d4e5f6";

fn theme_off_on_next_start(file: &str) -> bool {
    crashed_theme(parse_sentinel(file).as_ref(), Some(ID), Some(HASH))
}

#[test]
fn crash_guard_rules_match_old_behavior() {
    assert!(!theme_off_on_next_start(&format!(
        "{} reload",
        sentinel_text(ID, HASH, PAGE)
    )));
    assert!(theme_off_on_next_start(&sentinel_text(ID, HASH, PAGE)));
    assert!(!theme_off_on_next_start(""));
    assert!(!theme_off_on_next_start(&sentinel_text(
        "other", HASH, PAGE
    )));
    assert!(!theme_off_on_next_start(&sentinel_text(ID, "old", PAGE)));
    assert!(theme_off_on_next_start(&format!("{ID} {HASH}")));
    assert!(!theme_off_on_next_start(&format!("{ID} {HASH} reload")));
    assert_eq!(parse_sentinel("broken"), None);
    assert!(!theme_off_on_next_start("  "));
    assert_eq!(
        parse_sentinel(&format!("{} reload\n", sentinel_text(ID, HASH, PAGE))),
        Some(SentinelEntry {
            id: ID.to_owned(),
            hash: HASH.to_owned(),
            reload: true,
        })
    );
}

#[test]
fn reload_marks_own_sentinel_and_late_mark_leaves_next_page_alone() {
    let dir = tempfile::tempdir().unwrap();
    let sentinel = Sentinel::new(dir.path());
    sentinel.write_raw(OLD_PAGE).unwrap();
    assert!(sentinel.mark_reload_expected(OLD_PAGE).unwrap());
    assert_eq!(sentinel.read_raw(), format!("{OLD_PAGE} reload"));
    assert!(!sentinel.mark_reload_expected(OLD_PAGE).unwrap());
    assert_eq!(sentinel.read_raw(), format!("{OLD_PAGE} reload"));

    sentinel.write_raw(NEW_PAGE).unwrap();
    assert!(!sentinel.mark_reload_expected(OLD_PAGE).unwrap());
    assert_eq!(sentinel.read_raw(), NEW_PAGE);
}

#[test]
fn nothing_applying_marks_nothing_and_clears_only_own() {
    let dir = tempfile::tempdir().unwrap();
    let sentinel = Sentinel::new(dir.path());
    assert!(!sentinel.mark_reload_expected(OLD_PAGE).unwrap());
    assert!(!sentinel.mark_reload_expected("").unwrap());
    assert!(!sentinel.path().exists());
    assert_eq!(sentinel.read_raw(), "");

    sentinel.write_raw(NEW_PAGE).unwrap();
    assert!(!sentinel.clear_expected(Some(OLD_PAGE)).unwrap());
    assert_eq!(sentinel.read_raw(), NEW_PAGE);
    assert!(sentinel.clear_expected(Some(NEW_PAGE)).unwrap());
    assert!(!sentinel.path().exists());
    sentinel.write_raw(OLD_PAGE).unwrap();
    assert!(sentinel.clear_expected(None).unwrap());
    assert!(!sentinel.path().exists());
    assert!(sentinel.clear_expected(None).unwrap());
}

#[test]
fn mark_racing_next_page_never_overwrites_it() {
    let dir = tempfile::tempdir().unwrap();
    let sentinel = Arc::new(Sentinel::new(dir.path()));
    for _ in 0..100 {
        sentinel.write_raw(OLD_PAGE).unwrap();
        let marker = {
            let sentinel = Arc::clone(&sentinel);
            std::thread::spawn(move || sentinel.mark_reload_expected(OLD_PAGE).unwrap())
        };
        sentinel.write_raw(NEW_PAGE).unwrap();
        marker.join().unwrap();
        assert_eq!(sentinel.read_raw(), NEW_PAGE);
    }
}

#[test]
fn alive_freshness_controls_shutdown_clear() {
    let dir = tempfile::tempdir().unwrap();
    let sentinel = Sentinel::with_page(dir.path(), PAGE);
    sentinel.write_applying(ID, HASH).unwrap();
    assert!(!sentinel.clear_if_alive(false, 1000).unwrap());
    assert!(sentinel.path().exists());

    sentinel.report_alive(true, 1000);
    assert!(
        !sentinel
            .clear_if_alive(false, 1000 + ALIVE_FRESH_MS)
            .unwrap()
    );
    assert!(sentinel.path().exists());

    assert!(
        sentinel
            .clear_if_alive(true, 1000 + ALIVE_FRESH_MS + 5000)
            .unwrap()
    );
    assert!(!sentinel.path().exists());

    sentinel.write_applying(ID, HASH).unwrap();
    sentinel.report_alive(true, 2000);
    assert!(
        sentinel
            .clear_if_alive(false, 2000 + ALIVE_FRESH_MS - 1)
            .unwrap()
    );
    assert!(!sentinel.path().exists());
}
