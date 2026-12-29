use std::time::{SystemTime, UNIX_EPOCH};

use sc_app::Store;
use sc_i18n::Lang;
use sc_library::Library;
use sc_model::display::{artist_display, track_display};
use sc_player::{Player, SleepKind};
use sc_settings::{Language, SettingsHandle, StreamQuality};
use scd_tray::{MenuQuality, MenuState};

const DEFAULT_TOOLTIP: &str = "SoundCloud Desktop";

pub(crate) fn is_relevant(key: &str) -> bool {
    key == sc_auth::SLICE_KEY
        || key == sc_settings::SLICE_KEY
        || key == scd_settings::SLICE_KEY
        || key == scd_tray::SLICE_KEY
        || key == sc_app_icon::STATE_KEY
        || key == sc_player::NOW_KEY
        || key == sc_player::SLEEP_KEY
        || key == sc_library::SYNC_KEY
        || key == sc_cache::BULK_KEY
        || key == sc_import::STATE_KEY
        || key == sc_import::SYNC_KEY
        || key == sc_rooms::STATE_KEY
        || key == sc_pay::SUBSCRIPTION_KEY
        || key == sc_api::HOSTS_KEY
        || key == scd_updater::SLICE_KEY
        || key == scd_themes::LOOK_KEY
        || key.starts_with(sc_library::REACTION_FAMILY)
}

pub(crate) fn menu_state_of(
    store: &Store,
    version: &str,
    settings: &SettingsHandle,
    player: &Player,
    library: &Library,
) -> MenuState {
    let core = settings.get();
    let lang = map_lang(core.language);
    let now = player.now();
    let has_track = now.track.is_some();
    let can_like = now
        .track
        .as_deref()
        .is_some_and(|urn| !sc_local::is_local_urn(urn));
    let liked = now
        .track
        .as_deref()
        .filter(|_| can_like)
        .is_some_and(|urn| library.reaction(urn).liked);
    let now_playing = now_playing_line(player);
    let (sleep_minutes, sleep_end_of_track) = sleep_of(player);
    let (sync_pending, sync_error) = sync_of(store);
    let uq_allowed = uq_allowed_of(store);

    MenuState {
        disable_mini_player: store
            .get(scd_settings::SLICE_KEY)
            .and_then(|s| s.value.get("disable_mini_player")?.as_bool())
            .unwrap_or(false),
        lang,
        version: version.to_owned(),
        offline: offline_of(store),
        star_days: star_days_of(store),
        update_version: update_version_of(store),
        now_playing,
        has_track,
        playing: now.playing,
        liked,
        can_like,
        download: download_of(store),
        sync_pending,
        sync_error,
        sleep_minutes,
        sleep_end_of_track,
        room: room_of(store),
        quality: map_menu_quality(core.stream_quality),
        uq_allowed,
    }
}

pub(crate) fn tooltip_of(menu: &MenuState) -> String {
    match menu.now_playing.as_deref() {
        Some(line) if !line.is_empty() => format!("SoundCloud — {line}"),
        _ => DEFAULT_TOOLTIP.to_owned(),
    }
}

pub(crate) fn look_is_dark(store: &Store) -> bool {
    store
        .get(scd_themes::LOOK_KEY)
        .and_then(|slice| slice.value.get("scheme")?.as_str().map(|s| s != "white"))
        .unwrap_or(true)
}

pub(crate) fn uq_allowed_of(store: &Store) -> bool {
    store
        .get(sc_auth::SLICE_KEY)
        .and_then(|slice| slice.value.get("premium")?.as_bool())
        .unwrap_or(false)
        || store
            .get(sc_pay::SUBSCRIPTION_KEY)
            .and_then(|slice| slice.value.get("premium")?.as_bool())
            .unwrap_or(false)
}

pub(crate) fn map_stream_quality(quality: MenuQuality) -> StreamQuality {
    match quality {
        MenuQuality::Auto => StreamQuality::Auto,
        MenuQuality::Sq => StreamQuality::Sq,
        MenuQuality::Hq => StreamQuality::Hq,
        MenuQuality::Uq => StreamQuality::Uq,
    }
}

fn map_menu_quality(quality: StreamQuality) -> MenuQuality {
    match quality {
        StreamQuality::Auto => MenuQuality::Auto,
        StreamQuality::Sq => MenuQuality::Sq,
        StreamQuality::Hq => MenuQuality::Hq,
        StreamQuality::Uq => MenuQuality::Uq,
    }
}

fn now_playing_line(player: &Player) -> Option<String> {
    let track = player.current()?;
    let display = track_display(&track);
    let title = if display.title.is_empty() {
        track.title.trim()
    } else {
        display.title.trim()
    };
    let artist = artist_display(&track).primary;
    let artist = artist.trim();
    if title.is_empty() {
        return None;
    }
    if artist.is_empty() {
        Some(title.to_owned())
    } else {
        Some(format!("{title} - {artist}"))
    }
}

fn sleep_of(player: &Player) -> (Option<u32>, bool) {
    let sleep = player.sleep();
    match sleep.kind {
        Some(SleepKind::Track) => (None, true),
        Some(SleepKind::Time) => {
            let now_ms = epoch_ms();
            let remaining = sleep
                .ends_at
                .map(|ends| ends.saturating_sub(now_ms).div_ceil(60_000).max(1) as u32)
                .unwrap_or(1);
            (Some(remaining), false)
        }
        None => (None, false),
    }
}

fn offline_of(store: &Store) -> bool {
    store
        .get(sc_api::HOSTS_KEY)
        .and_then(|slice| slice.value.get("offline")?.as_bool())
        .unwrap_or(false)
}

fn star_days_of(store: &Store) -> Option<u32> {
    let slice = store.get(sc_pay::SUBSCRIPTION_KEY)?;
    if !slice.value.get("premium")?.as_bool()? {
        return None;
    }
    let until_sec = slice.value.get("premium_until")?.as_i64()?;
    if until_sec <= 0 {
        return None;
    }
    let now_ms = epoch_ms() as i64;
    let diff = until_sec.saturating_mul(1_000) - now_ms;
    if diff <= 0 {
        return Some(0);
    }
    Some(((diff + 86_399_999) / 86_400_000) as u32)
}

fn update_version_of(store: &Store) -> Option<String> {
    let slice = store.get(scd_updater::SLICE_KEY)?;
    let phase = slice.value.get("phase")?.get("name")?.as_str()?;
    if !matches!(phase, "available" | "ready" | "manual") {
        return None;
    }
    slice
        .value
        .get("release")?
        .get("version")?
        .as_str()
        .filter(|v| !v.is_empty())
        .map(str::to_owned)
}

fn download_of(store: &Store) -> Option<(u32, u32)> {
    if let Some(slice) = store.get(sc_cache::BULK_KEY)
        && let Some(active) = slice.value.get("active").filter(|v| !v.is_null())
    {
        let done = active.get("done").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
        let total = active.get("total").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
        if total > 0 {
            return Some((done, total));
        }
    }
    if let Some(slice) = store.get(sc_import::STATE_KEY)
        && let Some(phase) = slice.value.get("phase").and_then(|v| v.as_str())
        && matches!(phase, "running" | "saving")
    {
        let done = slice
            .value
            .get("save_done")
            .and_then(|v| v.as_u64())
            .unwrap_or(0) as u32;
        let total = slice
            .value
            .get("save_total")
            .and_then(|v| v.as_u64())
            .unwrap_or(0) as u32;
        if total > 0 {
            return Some((done, total));
        }
    }
    None
}

fn sync_of(store: &Store) -> (Option<u32>, bool) {
    if let Some(slice) = store.get(sc_library::SYNC_KEY)
        && let Some(phase) = slice.value.get("phase").and_then(|v| v.as_str())
        && phase != "synced"
    {
        let error = matches!(phase, "failed" | "delayed" | "dead" | "relogin");
        let pending = slice
            .value
            .get("status")
            .and_then(|st| st.get("pending_count")?.as_u64())
            .map(|n| n as u32);
        return (pending, error);
    }
    if let Some(slice) = store.get(sc_import::SYNC_KEY)
        && slice
            .value
            .get("running")
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
    {
        return (Some(1), false);
    }
    (None, false)
}

fn room_of(store: &Store) -> Option<(String, usize)> {
    let slice = store.get(sc_rooms::STATE_KEY)?;
    let phase = slice.value.get("phase")?.as_str()?;
    if phase == "idle" {
        return None;
    }
    let title = slice
        .value
        .get("title")
        .and_then(|v| v.as_str())
        .filter(|s| !s.trim().is_empty())
        .or_else(|| slice.value.get("code").and_then(|v| v.as_str()))
        .unwrap_or("Room")
        .to_owned();
    let count = slice
        .value
        .get("online_count")
        .and_then(|v| v.as_u64())
        .unwrap_or(0) as usize;
    Some((title, count))
}

fn map_lang(language: Language) -> Lang {
    match language {
        Language::En => Lang::En,
        Language::Ru => Lang::Ru,
        Language::Tr => Lang::Tr,
        Language::Ko => Lang::Ko,
        Language::Pt => Lang::Pt,
        Language::Es => Lang::Es,
        Language::Fr => Lang::Fr,
        Language::Uk => Lang::Uk,
        Language::De => Lang::De,
        Language::Ar => Lang::Ar,
    }
}

fn epoch_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}
