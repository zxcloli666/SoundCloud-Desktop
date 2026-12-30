use std::time::{SystemTime, UNIX_EPOCH};

use sc_app::Store;
use sc_i18n::Lang;
use scd_native_ui::resolve_lang;
use scd_paint::Color;
use scd_settings::{InterfaceFont, PerfMode};
use scd_themes::fonts::FontSlice;
use scd_themes::look::{LookSlice, ResolvedScheme};
use serde_json::Value;

use crate::model::{MiniPlayerGameLook, MiniPlayerMode, MiniPlayerModel};
use crate::store_track::{read_clock_pos, read_queue, read_track};

pub fn fallback_waveform_bars(seed_text: &str, count: usize) -> Vec<f32> {
    let mut seed: u32 = 2_166_136_261;
    for byte in seed_text.bytes() {
        seed ^= u32::from(byte);
        seed = seed.wrapping_mul(16_777_619);
    }
    let total = count.max(1);
    let mut bars = Vec::with_capacity(total);
    for idx in 0..total {
        seed = (seed ^ (seed >> 15)).wrapping_mul(2_246_822_519);
        let wave = ((idx as f32 / total as f32) * std::f32::consts::PI).sin();
        let jitter = (seed % 1000) as f32 / 1000.0;
        bars.push((0.18 + wave * 0.42 + jitter * 0.35).clamp(0.08, 1.0));
    }
    bars
}

#[derive(Debug, Clone, Default)]
pub struct RuntimeOverrides {
    pub click_through: bool,
    pub on_top_available: bool,
    pub on_top_unavailable_reason: Option<String>,
    pub show_remaining: bool,
    pub up_next_offset: usize,
    pub waveform_urn: Option<String>,
    pub waveform_bars: Vec<f32>,
}

impl RuntimeOverrides {
    pub fn desktop_default() -> Self {
        Self {
            on_top_available: true,
            ..Self::default()
        }
    }
}

pub fn is_clock_only_key(key: &str) -> bool {
    key == "player.clock"
}

pub fn is_miniplayer_slice_key(key: &str) -> bool {
    matches!(
        key,
        "player.deck"
            | "player.now"
            | "player.clock"
            | "player.queue"
            | "auth.session"
            | "api.hosts"
            | "palette.current"
            | "settings.core"
            | "settings.desktop"
            | "ui.perf"
            | "themes.look"
            | "themes.font"
            | "themes.active"
            | "themes.mini_player"
            | "miniplayer.lyric"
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

impl MiniPlayerModel {
    pub fn from_store(store: &Store, now_ms: u64, rt: &RuntimeOverrides) -> Self {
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
        let desktop = store.get("settings.desktop");
        let mode = read_mode(desktop.as_ref().map(|s| &*s.value));
        let game_look = read_game_look(desktop.as_ref().map(|s| &*s.value));
        let game_animations = desktop
            .as_ref()
            .and_then(|s| s.value.get("mini_player_game_animations")?.as_bool())
            .unwrap_or(false);
        let opacity = desktop
            .as_ref()
            .and_then(|s| s.value.get("mini_player_opacity")?.as_f64());
        let solid = desktop
            .as_ref()
            .and_then(|s| s.value.get("mini_player_solid")?.as_bool())
            .unwrap_or(false);
        let hide_click_through_border = desktop
            .as_ref()
            .and_then(|s| s.value.get("hide_click_through_border")?.as_bool())
            .unwrap_or(false);
        let volume_boost_200 = desktop
            .as_ref()
            .and_then(|s| s.value.get("volume_boost_200")?.as_bool())
            .unwrap_or(false);
        let karaoke_enabled = desktop
            .as_ref()
            .and_then(|s| s.value.get("mini_player_karaoke")?.as_bool())
            .unwrap_or(false);
        let lyric_line = karaoke_enabled
            .then(|| {
                store.get("miniplayer.lyric").and_then(|s| {
                    let trimmed = s.value.as_str()?.trim();
                    (!trimmed.is_empty()).then(|| trimmed.to_owned())
                })
            })
            .flatten();
        let click_through_hotkey = desktop
            .as_ref()
            .and_then(|s| {
                s.value
                    .get("global_hotkeys")?
                    .get("mini_player_click_through")?
                    .as_str()
                    .map(str::to_owned)
            })
            .unwrap_or_default();
        let stock_opacity = store
            .get("ui.perf")
            .and_then(|s| s.value.get("tray_stock_opacity")?.as_f64())
            .unwrap_or(0.80);
        let perf_mode = desktop
            .as_ref()
            .and_then(|s| s.value.get("perf_mode")?.as_str())
            .map(parse_perf_mode)
            .unwrap_or(PerfMode::Beauty);

        let (shuffle, repeat, up_next, up_next_count) = read_queue(store, rt.up_next_offset);
        let max_vol = if volume_boost_200 { 200 } else { 150 };
        let volume = store
            .get("player.now")
            .and_then(|s| s.value.get("volume")?.as_u64())
            .map(|v| v.min(max_vol) as u8)
            .unwrap_or(100);
        let track = if logged_in {
            read_track(store, lang, now_ms, rt)
        } else {
            None
        };
        let (aura_color, aura_secondary) = read_aura_colors(store);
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
            logged_in,
            offline,
            mode,
            game_look,
            game_animations,
            click_through: rt.click_through && mode == MiniPlayerMode::Game,
            hide_click_through_border,
            click_through_hotkey,
            on_top_available: rt.on_top_available,
            on_top_unavailable_reason: rt.on_top_unavailable_reason.clone(),
            show_remaining: rt.show_remaining,
            shuffle,
            repeat,
            volume,
            volume_boost_200,
            karaoke_enabled,
            lyric_line,
            track,
            up_next,
            up_next_count,
            aura_color,
            aura_secondary,
            opacity,
            stock_opacity,
            solid,
            perf_mode,
            look,
            font,
            active_theme_id,
        }
    }

    pub fn update_clock_from_store(&mut self, store: &Store, now_ms: u64) -> bool {
        let Some(track) = self.track.as_mut() else {
            return false;
        };
        let next = read_clock_pos(store, now_ms, track.duration_sec);
        let changed = (next - track.position_sec).abs() > 1e-3;
        track.position_sec = next;
        changed
    }
}

fn read_aura_colors(store: &Store) -> (Option<Color>, Option<Color>) {
    let Some(pal) = store.get("palette.current") else {
        return (None, None);
    };
    let Some(cover) = pal.value.get("cover") else {
        return (None, None);
    };
    let primary = cover
        .get("accent")
        .and_then(Value::as_str)
        .and_then(|hex| Color::from_hex(hex).ok())
        .or_else(|| read_rgb_array(cover.get("primary")));
    let secondary = read_rgb_array(cover.get("secondary"));
    (primary, secondary)
}

fn read_rgb_array(raw: Option<&Value>) -> Option<Color> {
    let arr = raw?.as_array()?;
    let r = arr.first()?.as_u64()?.min(255) as u8;
    let g = arr.get(1)?.as_u64()?.min(255) as u8;
    let b = arr.get(2)?.as_u64()?.min(255) as u8;
    Some(Color::rgb(r, g, b))
}

fn read_mode(desktop: Option<&Value>) -> MiniPlayerMode {
    match desktop.and_then(|d| d.get("mini_player_mode")?.as_str()) {
        Some("game") => MiniPlayerMode::Game,
        _ => MiniPlayerMode::Normal,
    }
}

fn read_game_look(desktop: Option<&Value>) -> MiniPlayerGameLook {
    match desktop.and_then(|d| d.get("mini_player_game_look")?.as_str()) {
        Some("full") => MiniPlayerGameLook::Full,
        _ => MiniPlayerGameLook::Compact,
    }
}

fn parse_perf_mode(raw: &str) -> PerfMode {
    match raw {
        "light" => PerfMode::Light,
        "medium" => PerfMode::Medium,
        _ => PerfMode::Beauty,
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
