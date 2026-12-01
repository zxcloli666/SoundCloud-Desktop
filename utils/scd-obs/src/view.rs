use std::time::{SystemTime, UNIX_EPOCH};

use sc_i18n::Lang;
use scd_settings::ObsTheme;
use serde::Serialize;

use crate::snapshot::Snapshot;

#[derive(Serialize)]
struct Labels {
    playing: String,
    paused: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct View<'a> {
    has_track: bool,
    title: &'a str,
    artist: &'a str,
    url: Option<&'a str>,
    cover_url: Option<String>,
    duration_ms: u32,
    position_ms: u64,
    playing: bool,
    running: bool,
    rate: f64,
    accent: &'a str,
    theme: ObsTheme,
    progress: bool,
    hide_paused: bool,
    lang: Lang,
    labels: Labels,
    updated_at: u64,
    seq: u64,
}

pub(crate) fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_millis() as u64)
}

pub(crate) fn json(snapshot: &Snapshot, origin: &str, lang: Option<&str>) -> String {
    let now = now_ms();
    let lang = lang.map_or(snapshot.look.lang, Lang::parse);
    let track = snapshot.track.as_ref();
    let view = View {
        has_track: track.is_some(),
        title: track.map_or("", |track| &track.title),
        artist: track.map_or("", |track| &track.artist),
        url: track.and_then(|track| track.url.as_deref()),
        cover_url: snapshot
            .artwork()
            .map(|artwork| format!("{origin}/cover?v={}", cover_key(artwork))),
        duration_ms: track.map_or(0, |track| track.duration_ms),
        position_ms: snapshot.position_ms(now),
        playing: snapshot.playing,
        running: snapshot.clock.running,
        rate: snapshot.clock.rate,
        accent: &snapshot.look.accent,
        theme: snapshot.look.theme,
        progress: snapshot.look.progress,
        hide_paused: snapshot.look.hide_paused,
        lang,
        labels: Labels {
            playing: sc_i18n::text(lang, "obs.now_playing"),
            paused: sc_i18n::text(lang, "obs.paused"),
        },
        updated_at: now,
        seq: snapshot.seq,
    };
    serde_json::to_string(&view).unwrap_or_default()
}

pub(crate) fn cover_key(artwork: &str) -> String {
    format!("{:x}", fingerprint(artwork))
}

fn fingerprint(source: &str) -> u64 {
    source.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    })
}
