use std::time::{SystemTime, UNIX_EPOCH};

use sc_app::Store;
use sc_i18n::Lang;
use scd_native_ui::resolve_lang;
use scd_settings::InterfaceFont;
use scd_themes::fonts::FontSlice;
use scd_themes::look::{LookSlice, ResolvedScheme};
use serde_json::Value;

use crate::menu::MenuQuality;
use crate::native_menu::actions::{MenuUpdate, NativeMenuModel};
use crate::native_menu::store_sections::{read_activity, read_star};
use crate::native_menu::store_track::{read_clock_pos, read_now_playing};

pub fn is_clock_only_key(key: &str) -> bool {
    key == "player.clock"
}

pub fn is_menu_slice_key(key: &str) -> bool {
    matches!(
        key,
        "player.deck"
            | "player.now"
            | "player.clock"
            | "auth.session"
            | "ui.activity"
            | "tray.status"
            | "miniplayer.status"
            | "settings.desktop"
            | "settings.core"
            | "palette.current"
            | "app_icon.state"
            | "api.hosts"
            | "pay.subscription"
            | "updater.status"
            | "themes.look"
            | "themes.font"
            | "themes.active"
    ) || key.starts_with("track:")
        || key.starts_with("local_track:")
        || key.starts_with("reaction:")
}

pub fn now_epoch_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

impl NativeMenuModel {
    pub fn from_store(store: &Store, app_version: &str, now_ms: u64) -> Self {
        let lang = store
            .get("settings.core")
            .and_then(|s| s.value.get("language")?.as_str().map(resolve_lang))
            .unwrap_or(Lang::En);
        let logged_in = store
            .get("auth.session")
            .and_then(|s| s.value.get("logged_in")?.as_bool())
            .unwrap_or(false);
        let offline = store
            .get("api.hosts")
            .and_then(|s| s.value.get("offline")?.as_bool())
            .unwrap_or(false);
        let (app_icon_version, app_icon_is_default) = store
            .get("app_icon.state")
            .map(|s| {
                let ver = s.value.get("version").and_then(Value::as_u64).unwrap_or(0);
                let preset = s
                    .value
                    .get("preset")
                    .and_then(Value::as_str)
                    .unwrap_or("default");
                (ver, preset == "default")
            })
            .unwrap_or((0, true));
        let update = read_update(store);
        let now_playing = logged_in
            .then(|| read_now_playing(store, lang, now_ms))
            .flatten();
        let (activities, room, sleep) = if logged_in {
            read_activity(store, lang, now_ms)
        } else {
            (Vec::new(), None, None)
        };
        let star = read_star(store, lang, now_ms);
        let quality = read_quality(store);
        let uq_allowed = store
            .get("auth.session")
            .and_then(|s| s.value.get("premium")?.as_bool())
            .unwrap_or(false)
            || store
                .get("pay.subscription")
                .and_then(|s| s.value.get("premium")?.as_bool())
                .unwrap_or(false);
        let mini_player_open = store
            .get("miniplayer.status")
            .and_then(|s| s.value.get("open")?.as_bool())
            .unwrap_or(false);
        let look = store
            .get("themes.look")
            .and_then(|s| serde_json::from_value::<LookSlice>((*s.value).clone()).ok())
            .unwrap_or_else(default_look);
        let font = store
            .get("themes.font")
            .and_then(|s| serde_json::from_value::<FontSlice>((*s.value).clone()).ok())
            .unwrap_or_else(default_font);
        let active_theme_id = store
            .get("themes.active")
            .and_then(|s| s.value.get("id")?.as_str().map(str::to_owned));

        Self {
            lang,
            app_version: app_version.to_owned(),
            logged_in,
            offline,
            app_icon_version,
            app_icon_is_default,
            update,
            now_playing,
            activities,
            room,
            sleep,
            star,
            quality,
            uq_allowed,
            disable_mini_player: store
                .get("settings.desktop")
                .and_then(|s| s.value.get("disable_mini_player")?.as_bool())
                .unwrap_or(false),
            mini_player_open,
            look,
            font,
            active_theme_id,
        }
    }

    pub fn update_clock_from_store(&mut self, store: &Store, now_ms: u64) -> bool {
        let Some(np) = self.now_playing.as_mut() else {
            return false;
        };
        let next = read_clock_pos(store, now_ms, np.duration_sec);
        let changed = (next - np.position_sec).abs() > 1e-4;
        np.position_sec = next;
        changed
    }

    pub fn refresh_sleep_countdown(&mut self, now_ms: u64) -> bool {
        let Some(sleep) = self.sleep.as_mut() else {
            return false;
        };
        if sleep.end_of_track {
            return false;
        }
        let Some(ends) = sleep.ends_at_ms else {
            return false;
        };
        let rem = ends.saturating_sub(now_ms) / 1000;
        if rem != sleep.remaining_secs {
            sleep.remaining_secs = rem;
            true
        } else {
            false
        }
    }
}

fn read_update(store: &Store) -> Option<MenuUpdate> {
    let slice = store.get("updater.status")?;
    let phase = slice.value.get("phase")?.get("name")?.as_str()?;
    if !matches!(phase, "available" | "ready" | "manual") {
        return None;
    }
    let version = slice
        .value
        .get("release")?
        .get("version")?
        .as_str()
        .filter(|v| !v.is_empty())?
        .to_owned();
    let self_update = slice
        .value
        .get("info")
        .and_then(|i| i.get("self_update")?.as_bool())
        .unwrap_or(false);
    Some(MenuUpdate {
        version,
        ready: matches!(phase, "ready" | "available"),
        self_update,
    })
}

fn read_quality(store: &Store) -> MenuQuality {
    let Some(slice) = store.get("settings.core") else {
        return MenuQuality::Auto;
    };
    match slice.value.get("stream_quality").and_then(Value::as_str) {
        Some("sq") => MenuQuality::Sq,
        Some("hq") => MenuQuality::Hq,
        Some("uq") => MenuQuality::Uq,
        _ => MenuQuality::Auto,
    }
}

fn default_look() -> LookSlice {
    LookSlice {
        scheme: ResolvedScheme::Dark,
        preset: Default::default(),
        perf_mode: Default::default(),
        accent: "#ff5500".to_owned(),
        bg: "#08080a".to_owned(),
        from_theme: None,
        vars: Default::default(),
    }
}

fn default_font() -> FontSlice {
    FontSlice {
        font: InterfaceFont::System,
        family: String::new(),
        stack: String::new(),
        custom_name: String::new(),
        custom_file: String::new(),
        custom_url: None,
        overridden_by_theme: None,
    }
}
