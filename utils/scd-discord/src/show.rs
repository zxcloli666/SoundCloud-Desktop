use scd_settings::{DiscordRpcMode, DiscordRpcStatus};

use crate::activity::{Activity, Button, Party, StatusLine};
use crate::input::{Input, TrackInfo};
use crate::text;

const FALLBACK_IMAGE: &str = "soundcloud_logo";

pub fn build(input: &Input) -> Option<Activity> {
    let prefs = input.prefs;
    let track = input.track.as_ref()?;
    if !prefs.enabled || (!input.playing && prefs.hide_paused) {
        return None;
    }
    let title = text::fit(&track.title);
    let artist = text::fit(&track.artist);
    let lyric = lyric(input);
    let paused = sc_i18n::text(input.lang, "discord.paused");

    let mut shown = Activity {
        name: header(prefs.mode, prefs.status, track),
        details: None,
        state: None,
        status_line: status_line(prefs.mode, prefs.status, input.playing),
        large_image: image(track),
        large_text: None,
        start: None,
        end: None,
        party: party_of(input.party.as_ref()),
        button: None,
    };
    match prefs.mode {
        DiscordRpcMode::Track => {
            shown.details = title;
            shown.state = match &lyric {
                Some(line) => Some(line.clone()),
                None if input.playing => artist.clone(),
                None => Some(paused),
            };
            if lyric.is_some() {
                shown.large_text = artist;
            }
        }
        DiscordRpcMode::Artist => {
            shown.details = artist;
            shown.state = match &lyric {
                Some(line) => Some(line.clone()),
                None if input.playing => None,
                None => Some(paused),
            };
        }
        DiscordRpcMode::Activity => {
            if !input.playing {
                shown.details = Some(paused);
            }
        }
    }
    if input.playing {
        stamp(&mut shown, input, track);
    }
    if prefs.button
        && let Some(url) = track.url.as_deref().and_then(text::track_url)
    {
        shown.button = Some(Button {
            label: sc_i18n::text(input.lang, "discord.listen"),
            url,
        });
    }
    Some(shown)
}

fn lyric(input: &Input) -> Option<String> {
    let prefs = input.prefs;
    if !prefs.lyrics || !input.playing || prefs.mode == DiscordRpcMode::Activity {
        return None;
    }
    text::fit(input.lyric.as_deref()?)
}

fn party_of(party: Option<&Party>) -> Option<Party> {
    let party = party.filter(|party| !party.id.is_empty())?;
    let max = party.max.max(1);
    Some(Party {
        id: party.id.clone(),
        size: party.size.clamp(1, max),
        max,
    })
}

fn status_line(mode: DiscordRpcMode, status: DiscordRpcStatus, playing: bool) -> StatusLine {
    match (mode, status) {
        (DiscordRpcMode::Activity, _) | (_, DiscordRpcStatus::App) => StatusLine::Name,
        (DiscordRpcMode::Track, DiscordRpcStatus::Artist) if playing => StatusLine::State,
        _ => StatusLine::Details,
    }
}

fn header(mode: DiscordRpcMode, status: DiscordRpcStatus, track: &TrackInfo) -> Option<String> {
    let source = match (mode, status) {
        (DiscordRpcMode::Activity, _) | (_, DiscordRpcStatus::App) => return None,
        (DiscordRpcMode::Track, DiscordRpcStatus::Track) => &track.title,
        _ => &track.artist,
    };
    text::name(source)
}

fn image(track: &TrackInfo) -> String {
    match &track.artwork {
        Some(url) => text::large_artwork(url),
        None => FALLBACK_IMAGE.to_owned(),
    }
}

fn stamp(shown: &mut Activity, input: &Input, track: &TrackInfo) {
    let rate = if input.rate > 0.0 { input.rate } else { 1.0 };
    let start = (input.at_ms as f64 / 1000.0 - input.pos / rate).round() as i64;
    shown.start = Some(start);
    if track.duration_ms > 0 {
        let length = (f64::from(track.duration_ms) / 1000.0 / rate).round() as i64;
        shown.end = Some(start + length);
    }
}
