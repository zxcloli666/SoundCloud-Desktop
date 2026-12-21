use sc_app::Store;
use sc_i18n::Lang;
use scd_native_ui::t;
use serde_json::Value;

use crate::native_menu::actions::{MenuBadge, MenuNowPlaying};

const LOCAL_PREFIX: &str = "local:track:";

pub(crate) fn read_now_playing(store: &Store, lang: Lang, now_ms: u64) -> Option<MenuNowPlaying> {
    let now = store.get("player.now")?;
    let urn = now.value.get("track")?.as_str()?.to_owned();
    let playing = now
        .value
        .get("playing")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let quality = now.value.get("quality").and_then(Value::as_str);
    let source = now.value.get("source").and_then(Value::as_str);
    let is_local = urn.starts_with(LOCAL_PREFIX);

    let (title, artist, cover_url, fallback_dur) = resolve_track(store, &urn);
    let deck_dur = store
        .get("player.deck")
        .and_then(|d| d.value.get("duration")?.as_f64())
        .filter(|d| *d > 0.0);
    let duration_sec = deck_dur.unwrap_or(fallback_dur);
    let position_sec = read_clock_pos(store, now_ms, duration_sec);
    let liked = if is_local {
        false
    } else {
        store
            .get(&format!("reaction:{urn}"))
            .and_then(|r| r.value.get("liked")?.as_bool())
            .unwrap_or(false)
    };
    let badge = if is_local {
        Some(MenuBadge::Offline(t(lang, "tray.cache")))
    } else if quality == Some("uq") {
        Some(MenuBadge::Accent("UQ".to_owned()))
    } else if quality == Some("hq") {
        Some(MenuBadge::Accent("HQ".to_owned()))
    } else if quality == Some("sq") {
        Some(MenuBadge::Neutral("SQ".to_owned()))
    } else if source == Some("storage") {
        Some(MenuBadge::Offline(t(lang, "tray.cache")))
    } else {
        None
    };

    Some(MenuNowPlaying {
        urn,
        title,
        artist,
        cover_url,
        is_local,
        playing,
        liked,
        badge,
        position_sec,
        duration_sec,
    })
}

pub(crate) fn read_clock_pos(store: &Store, now_ms: u64, duration_sec: f64) -> f64 {
    let Some(clock) = store.get("player.clock") else {
        return 0.0;
    };
    let pos = clock
        .value
        .get("pos")
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    let at = clock.value.get("at").and_then(Value::as_u64).unwrap_or(0);
    let rate = clock
        .value
        .get("rate")
        .and_then(Value::as_f64)
        .unwrap_or(1.0);
    let running = clock
        .value
        .get("playing")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let raw = if running && at > 0 && now_ms > at {
        pos + ((now_ms - at) as f64 / 1000.0) * rate
    } else {
        pos
    };
    if duration_sec > 0.0 {
        raw.clamp(0.0, duration_sec)
    } else {
        raw.max(0.0)
    }
}

fn resolve_track(store: &Store, urn: &str) -> (String, String, Option<String>, f64) {
    if let Some(slice) = store.get(&format!("track:{urn}")) {
        let v = &slice.value;
        let title = v
            .get("display")
            .and_then(|d| d.get("title")?.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .or_else(|| {
                v.get("title")?
                    .as_str()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
            })
            .unwrap_or(urn)
            .to_owned();
        let artist = v
            .get("display")
            .and_then(|d| d.get("artist_line")?.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .or_else(|| v.get("user")?.get("username")?.as_str().map(str::trim))
            .unwrap_or("")
            .to_owned();
        let cover = v
            .get("artwork_url")
            .and_then(Value::as_str)
            .or_else(|| v.get("user")?.get("avatar_url")?.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned);
        let dur_ms = v.get("duration").and_then(Value::as_f64).unwrap_or(0.0);
        return (
            title,
            artist,
            cover,
            if dur_ms > 0.0 { dur_ms / 1000.0 } else { 0.0 },
        );
    }
    if let Some(slice) = store.get(&format!("local_track:{urn}")) {
        let v = &slice.value;
        let track = v.get("track");
        let title = track
            .and_then(|t| t.get("title")?.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .or_else(|| {
                v.get("file_name")?
                    .as_str()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
            })
            .unwrap_or(urn)
            .to_owned();
        let artist = v
            .get("artist")
            .and_then(Value::as_str)
            .or_else(|| track?.get("user")?.get("username")?.as_str())
            .map(str::trim)
            .unwrap_or("")
            .to_owned();
        let cover = track
            .and_then(|t| t.get("artwork_url")?.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned);
        let ms = v
            .get("duration_ms")
            .and_then(Value::as_f64)
            .or_else(|| track?.get("duration")?.as_f64())
            .unwrap_or(0.0);
        return (
            title,
            artist,
            cover,
            if ms > 0.0 { ms / 1000.0 } else { 0.0 },
        );
    }
    (urn.to_owned(), String::new(), None, 0.0)
}
