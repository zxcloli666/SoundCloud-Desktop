use sc_i18n::Lang;
use scd_settings::{DiscordRpcMode, DiscordRpcStatus};

use super::fixtures::{NOW_MS, input};
use crate::activity::{Activity, Party, StatusLine};
use crate::show::build;

fn with(mode: DiscordRpcMode, status: DiscordRpcStatus, playing: bool) -> Option<Activity> {
    let mut sample = input();
    sample.prefs.mode = mode;
    sample.prefs.status = status;
    sample.playing = playing;
    build(&sample)
}

#[test]
fn track_mode_follows_the_status_choice() {
    let line = |status| {
        with(DiscordRpcMode::Track, status, true)
            .unwrap()
            .status_line
    };
    assert_eq!(line(DiscordRpcStatus::Track), StatusLine::Details);
    assert_eq!(line(DiscordRpcStatus::Artist), StatusLine::State);
    assert_eq!(line(DiscordRpcStatus::App), StatusLine::Name);
}

#[test]
fn track_mode_shows_title_and_artist() {
    let shown = with(DiscordRpcMode::Track, DiscordRpcStatus::Track, true).unwrap();
    assert_eq!(shown.name.as_deref(), Some("AMG CRUSH"));
    assert_eq!(shown.details.as_deref(), Some("AMG CRUSH"));
    assert_eq!(shown.state.as_deref(), Some("CODE80"));
    assert_eq!(
        shown.large_image,
        "https://i1.sndcdn.com/artworks-abc-t500x500.jpg"
    );
}

#[test]
fn header_name_follows_mode_and_status() {
    let name = |mode, status| with(mode, status, true).unwrap().name;
    assert_eq!(
        name(DiscordRpcMode::Track, DiscordRpcStatus::Artist).as_deref(),
        Some("CODE80")
    );
    assert_eq!(
        name(DiscordRpcMode::Artist, DiscordRpcStatus::Track).as_deref(),
        Some("CODE80")
    );
    assert_eq!(name(DiscordRpcMode::Track, DiscordRpcStatus::App), None);
    assert_eq!(
        name(DiscordRpcMode::Activity, DiscordRpcStatus::Artist),
        None
    );
}

#[test]
fn artist_mode_shows_only_the_artist_while_playing() {
    let shown = with(DiscordRpcMode::Artist, DiscordRpcStatus::Track, true).unwrap();
    assert_eq!(shown.details.as_deref(), Some("CODE80"));
    assert_eq!(shown.state, None);
    assert_eq!(shown.status_line, StatusLine::Details);
}

#[test]
fn activity_mode_is_bare_while_playing_and_paused_label_when_paused() {
    let playing = with(DiscordRpcMode::Activity, DiscordRpcStatus::Track, true).unwrap();
    assert_eq!((playing.details, playing.state), (None, None));
    assert_eq!(playing.status_line, StatusLine::Name);
    let paused = with(DiscordRpcMode::Activity, DiscordRpcStatus::Track, false).unwrap();
    assert_eq!(paused.details.as_deref(), Some("Paused"));
}

#[test]
fn paused_track_never_uses_the_state_line_for_the_status() {
    let shown = with(DiscordRpcMode::Track, DiscordRpcStatus::Artist, false).unwrap();
    assert_eq!(shown.status_line, StatusLine::Details);
    assert_eq!(shown.state.as_deref(), Some("Paused"));
    assert_eq!((shown.start, shown.end), (None, None));
}

#[test]
fn paused_label_follows_the_language() {
    let mut sample = input();
    sample.playing = false;
    sample.lang = Lang::Ru;
    assert_eq!(build(&sample).unwrap().state.as_deref(), Some("На паузе"));
}

#[test]
fn hide_when_paused_clears() {
    let mut sample = input();
    sample.playing = false;
    sample.prefs.hide_paused = true;
    assert_eq!(build(&sample), None);
    sample.playing = true;
    assert!(build(&sample).is_some());
}

#[test]
fn no_track_or_disabled_shows_nothing() {
    let mut sample = input();
    sample.prefs.enabled = false;
    assert_eq!(build(&sample), None);
    let mut sample = input();
    sample.track = None;
    assert_eq!(build(&sample), None);
}

#[test]
fn button_follows_the_setting_and_drops_the_query() {
    let mut sample = input();
    let button = build(&sample).unwrap().button.unwrap();
    assert_eq!(button.label, "Listen on SoundCloud");
    assert_eq!(button.url, "https://soundcloud.com/code80/amg-crush");
    sample.prefs.button = false;
    assert_eq!(build(&sample).unwrap().button, None);
    sample.prefs.button = true;
    sample.track.as_mut().unwrap().url = None;
    assert_eq!(build(&sample).unwrap().button, None);
    sample.track.as_mut().unwrap().url = Some("https://soundcloud.com/a/b".to_owned());
    sample.lang = Lang::Ko;
    assert_eq!(
        build(&sample).unwrap().button.unwrap().label,
        "SoundCloud에서 듣기"
    );
}

#[test]
fn lyric_line_replaces_the_state_in_track_and_artist_modes() {
    let mut sample = input();
    sample.prefs.lyrics = true;
    sample.lyric = Some("  la la la  ".to_owned());
    let shown = build(&sample).unwrap();
    assert_eq!(shown.state.as_deref(), Some("la la la"));
    assert_eq!(shown.large_text.as_deref(), Some("CODE80"));
    sample.prefs.mode = DiscordRpcMode::Artist;
    let shown = build(&sample).unwrap();
    assert_eq!(shown.state.as_deref(), Some("la la la"));
    assert_eq!(shown.large_text, None);
}

#[test]
fn lyric_line_is_ignored_when_off_paused_blank_or_in_activity_mode() {
    let mut sample = input();
    sample.lyric = Some("line".to_owned());
    assert_eq!(build(&sample).unwrap().state.as_deref(), Some("CODE80"));
    sample.prefs.lyrics = true;
    sample.lyric = Some("   ".to_owned());
    assert_eq!(build(&sample).unwrap().state.as_deref(), Some("CODE80"));
    sample.lyric = None;
    assert_eq!(build(&sample).unwrap().state.as_deref(), Some("CODE80"));
    sample.lyric = Some("line".to_owned());
    sample.playing = false;
    assert_eq!(build(&sample).unwrap().state.as_deref(), Some("Paused"));
    sample.playing = true;
    sample.prefs.mode = DiscordRpcMode::Activity;
    assert_eq!(build(&sample).unwrap().state, None);
}

#[test]
fn timestamps_come_from_the_position() {
    let shown = build(&input()).unwrap();
    let start = NOW_MS / 1000 - 30;
    assert_eq!(shown.start, Some(start));
    assert_eq!(shown.end, Some(start + 120));
}

#[test]
fn timestamps_scale_with_the_playback_rate() {
    let mut sample = input();
    sample.rate = 2.0;
    let shown = build(&sample).unwrap();
    let start = NOW_MS / 1000 - 15;
    assert_eq!(shown.start, Some(start));
    assert_eq!(shown.end, Some(start + 60));
}

#[test]
fn unknown_duration_has_no_end() {
    let mut sample = input();
    sample.track.as_mut().unwrap().duration_ms = 0;
    let shown = build(&sample).unwrap();
    assert!(shown.start.is_some());
    assert_eq!(shown.end, None);
}

#[test]
fn texts_respect_the_discord_limits_with_multibyte_text() {
    let mut sample = input();
    let track = sample.track.as_mut().unwrap();
    track.title = "ж".repeat(200);
    track.artist = "🎵".repeat(100);
    let shown = build(&sample).unwrap();
    assert_eq!(shown.details.unwrap().chars().count(), 128);
    assert_eq!(shown.name.unwrap().chars().count(), 128);
    let state = shown.state.unwrap();
    assert!(state.encode_utf16().count() <= 128);
    assert_eq!(state.chars().count(), 64);
}

#[test]
fn missing_artwork_uses_the_app_logo() {
    let mut sample = input();
    sample.track.as_mut().unwrap().artwork = None;
    assert_eq!(build(&sample).unwrap().large_image, "soundcloud_logo");
}

#[test]
fn near_ignores_small_timestamp_drift_only() {
    let base = build(&input()).unwrap();
    let mut jitter = base.clone();
    jitter.start = base.start.map(|start| start + 1);
    jitter.end = base.end.map(|end| end + 1);
    assert!(base.near(&jitter));
    let mut seek = base.clone();
    seek.start = base.start.map(|start| start - 10);
    assert!(!base.near(&seek));
    let mut other = base.clone();
    other.details = Some("other".to_owned());
    assert!(!base.near(&other));
}

#[test]
fn party_size_stays_within_bounds_and_drops_empty_id() {
    let mut sample = input();
    sample.party = Some(Party {
        id: String::new(),
        size: 2,
        max: 10,
    });
    assert_eq!(build(&sample).unwrap().party, None);

    sample.party = Some(Party {
        id: "together-7-100".to_owned(),
        size: 0,
        max: 10,
    });
    assert_eq!(
        build(&sample).unwrap().party,
        Some(Party {
            id: "together-7-100".to_owned(),
            size: 1,
            max: 10,
        })
    );

    sample.party = Some(Party {
        id: "together-7-100".to_owned(),
        size: 15,
        max: 10,
    });
    assert_eq!(
        build(&sample).unwrap().party,
        Some(Party {
            id: "together-7-100".to_owned(),
            size: 10,
            max: 10,
        })
    );
}
