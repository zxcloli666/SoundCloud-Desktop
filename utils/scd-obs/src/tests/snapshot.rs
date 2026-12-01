use scd_settings::ObsTheme;

use super::fixtures::{AT_MS, input};
use crate::snapshot::Snapshot;

fn snap(edit: impl FnOnce(&mut crate::input::Input)) -> Snapshot {
    let mut sample = input();
    edit(&mut sample);
    Snapshot::of(&sample, 0)
}

fn heard(edit: impl FnOnce(&mut crate::input::Input)) -> bool {
    snap(edit).differs_from(&snap(|_| {}))
}

#[test]
fn a_plain_position_tick_is_not_heard() {
    assert!(!heard(|sample| {
        sample.clock.at_ms = AT_MS + 1_000;
        sample.clock.pos_ms = 13_000.0;
    }));
    assert!(!heard(|sample| {
        sample.clock.at_ms = AT_MS + 1_000;
        sample.clock.pos_ms = 13_300.0;
    }));
}

#[test]
fn seek_pause_resume_and_rate_are_heard() {
    assert!(heard(|sample| sample.clock.pos_ms = 90_000.0));
    assert!(heard(|sample| sample.playing = false));
    assert!(heard(|sample| sample.clock.running = false));
    assert!(heard(|sample| sample.clock.rate = 1.5));
}

#[test]
fn a_seek_while_paused_is_heard() {
    let paused = snap(|sample| {
        sample.playing = false;
        sample.clock.running = false;
    });
    let mut moved = input();
    moved.playing = false;
    moved.clock.running = false;
    moved.clock.pos_ms = 40_000.0;
    assert!(Snapshot::of(&moved, 0).differs_from(&paused));
}

#[test]
fn track_and_look_changes_are_heard() {
    assert!(heard(
        |sample| sample.track.as_mut().unwrap().title = "Other".to_owned()
    ));
    assert!(heard(|sample| sample.track = None));
    assert!(heard(|sample| sample.prefs.theme = ObsTheme::Vinyl));
    assert!(heard(|sample| sample.prefs.progress = false));
    assert!(heard(|sample| sample.prefs.hide_paused = true));
    assert!(heard(|sample| sample.prefs.accent = "#00ff00".to_owned()));
    assert!(heard(|sample| sample.lang = sc_i18n::Lang::Ru));
}

#[test]
fn clock_noise_without_a_track_is_not_heard() {
    let bare = |pos: f64| {
        let mut sample = input();
        sample.track = None;
        sample.clock.pos_ms = pos;
        Snapshot::of(&sample, 0)
    };
    assert!(!bare(50_000.0).differs_from(&bare(0.0)));
}

#[test]
fn position_runs_with_the_rate_and_stops_at_the_duration() {
    let sample = snap(|sample| sample.clock.rate = 2.0);
    assert_eq!(sample.position_ms(AT_MS + 1_000), 14_000);
    assert_eq!(sample.position_ms(AT_MS + 10_000_000), 243_000);
    let frozen = snap(|sample| sample.clock.running = false);
    assert_eq!(frozen.position_ms(AT_MS + 5_000), 12_000);
}

#[test]
fn hidden_while_paused_only_when_asked() {
    let paused = |hide| {
        snap(|sample| {
            sample.playing = false;
            sample.prefs.hide_paused = hide;
        })
    };
    assert_eq!(paused(false).text(), "M83 - Midnight City");
    assert_eq!(paused(true).text(), "");
}
