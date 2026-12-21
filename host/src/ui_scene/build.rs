use sc_app::Store;
use sc_palette::{CurrentPalette, Rgb, tint_from_rgb};
use scd_boot::RENDER_MODE_KEY;
use scd_settings::DesktopSettings;
use scd_themes::LOOK_KEY;
use scd_themes::look::LookSlice;
use scd_wallpaper::STATE_KEY as WALLPAPER_STATE_KEY;
use serde_json::Value;

use super::types::{
    AmbientSceneView, DEFAULT_A, DEFAULT_B, DEFAULT_C, DeckSceneMotion, DeckSceneView,
    GlowSceneView, MomentsSceneView,
};
use crate::ui_perf::compute_perf;
use crate::ui_shell::UI_SHELL_KEY;

const PLAYER_NOW_KEY: &str = "player.now";
const DEFAULT_ACCENT: &str = "#ff5500";

pub(crate) fn is_relevant(key: &str, store: &Store) -> bool {
    if key == LOOK_KEY
        || key == RENDER_MODE_KEY
        || key == scd_settings::SLICE_KEY
        || key == WALLPAPER_STATE_KEY
        || key == sc_palette::CURRENT_KEY
        || key == PLAYER_NOW_KEY
        || key == UI_SHELL_KEY
    {
        return true;
    }
    let Some(urn) = read_now_urn(store) else {
        return false;
    };
    key.strip_prefix("track:").is_some_and(|u| u == urn)
}

fn read_desktop_scene_flags(store: &Store) -> (bool, bool) {
    store
        .get(scd_settings::SLICE_KEY)
        .and_then(|s| serde_json::from_value::<DesktopSettings>((*s.value).clone()).ok())
        .map(|d| (d.live_background, d.cover_tint))
        .unwrap_or((true, false))
}

fn read_accent(store: &Store) -> String {
    if let Some(look) = store
        .get(LOOK_KEY)
        .and_then(|s| serde_json::from_value::<LookSlice>((*s.value).clone()).ok())
        && !look.accent.trim().is_empty()
    {
        return look.accent;
    }
    store
        .get(scd_settings::SLICE_KEY)
        .and_then(|s| serde_json::from_value::<DesktopSettings>((*s.value).clone()).ok())
        .map(|d| d.accent_color)
        .filter(|c| !c.trim().is_empty())
        .unwrap_or_else(|| DEFAULT_ACCENT.to_owned())
}

fn has_wallpaper(store: &Store) -> bool {
    store.get(WALLPAPER_STATE_KEY).is_some_and(|s| {
        s.value
            .get("url")
            .and_then(Value::as_str)
            .is_some_and(|u| !u.trim().is_empty())
    })
}

fn read_palette(store: &Store) -> Option<CurrentPalette> {
    store
        .get(sc_palette::CURRENT_KEY)
        .and_then(|s| serde_json::from_value::<CurrentPalette>((*s.value).clone()).ok())
}

fn read_now_urn(store: &Store) -> Option<String> {
    store
        .get(PLAYER_NOW_KEY)?
        .value
        .get("track")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
}

fn read_playing(store: &Store) -> bool {
    store
        .get(PLAYER_NOW_KEY)
        .and_then(|s| s.value.get("playing").and_then(Value::as_bool))
        .unwrap_or(false)
}

fn read_lyrics_open(store: &Store) -> bool {
    store
        .get(UI_SHELL_KEY)
        .and_then(|s| s.value.get("lyrics_open").and_then(Value::as_bool))
        .unwrap_or(false)
}

fn rgb_css(c: Rgb) -> String {
    format!("rgb({} {} {})", c[0], c[1], c[2])
}

fn parse_hex(raw: &str) -> Option<Rgb> {
    let digits = raw.trim().strip_prefix('#')?;
    if digits.len() != 6 || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let r = u8::from_str_radix(&digits[0..2], 16).ok()?;
    let g = u8::from_str_radix(&digits[2..4], 16).ok()?;
    let b = u8::from_str_radix(&digits[4..6], 16).ok()?;
    Some([r, g, b])
}

fn lighten(rgb: Rgb, amount: f64) -> Rgb {
    rgb.map(|c| {
        (f64::from(c) + (255.0 - f64::from(c)) * amount)
            .round()
            .clamp(0.0, 255.0) as u8
    })
}

fn darken(rgb: Rgb, amount: f64) -> Rgb {
    rgb.map(|c| (f64::from(c) * (1.0 - amount)).round().clamp(0.0, 255.0) as u8)
}

fn accent_glow_orbs(hex: &str) -> Option<(String, String, String)> {
    let rgb = parse_hex(hex)?;
    let a = rgb_css(tint_from_rgb(rgb));
    let b = rgb_css(tint_from_rgb(lighten(rgb, 0.25)));
    let c = rgb_css(tint_from_rgb(darken(rgb, 0.35)));
    Some((a, b, c))
}

pub fn build_deck(store: &Store) -> DeckSceneView {
    let perf = compute_perf(store);
    let (live_background, _) = read_desktop_scene_flags(store);
    let palette = read_palette(store).and_then(|p| p.scene);
    let (key, colors, css_a, css_b) = match palette {
        Some(scene) => {
            let c1 = rgb_css(scene.colors[1]);
            let c2 = rgb_css(scene.colors[2]);
            (Some(scene.key), Some(scene.colors), Some(c1), Some(c2))
        }
        None => (None, None, None, None),
    };
    let live = live_background && !perf.light && colors.is_some();
    let animate = live && read_playing(store) && !read_lyrics_open(store);
    DeckSceneView {
        live,
        animate,
        key,
        colors,
        css_a,
        css_b,
        motion: DeckSceneMotion::default(),
    }
}

pub fn build_glow(store: &Store) -> GlowSceneView {
    let perf = compute_perf(store);
    let (_, cover_tint) = read_desktop_scene_flags(store);
    let quiet = cover_tint || has_wallpaper(store);
    let (a, b, c) = accent_glow_orbs(&read_accent(store)).unwrap_or_else(|| {
        (
            DEFAULT_A.to_owned(),
            DEFAULT_B.to_owned(),
            DEFAULT_C.to_owned(),
        )
    });
    let (cover_a, cover_b) = if cover_tint {
        match read_palette(store).and_then(|p| p.cover) {
            Some(cover) => (
                Some(rgb_css(cover.tint_primary)),
                Some(rgb_css(cover.tint_secondary)),
            ),
            None => (None, None),
        }
    } else {
        (None, None)
    };
    GlowSceneView {
        live: !quiet,
        animate: !perf.light,
        drift: !perf.light,
        a,
        b,
        c,
        cover_tint,
        cover_a,
        cover_b,
    }
}

pub fn build_ambient(store: &Store) -> AmbientSceneView {
    let perf = compute_perf(store);
    let cover_raw = read_now_urn(store).and_then(|urn| {
        let slice = store.get(&format!("track:{urn}"))?;
        let v = &slice.value;
        v.get("artwork_url")
            .and_then(Value::as_str)
            .filter(|s| !s.trim().is_empty())
            .or_else(|| {
                v.pointer("/user/avatar_url")
                    .and_then(Value::as_str)
                    .filter(|s| !s.trim().is_empty())
            })
            .map(ToOwned::to_owned)
    });
    let live = !perf.light && cover_raw.is_some();
    AmbientSceneView {
        live,
        animate: live,
        cover_raw,
    }
}

pub fn build_moments(
    store: &Store,
    cover_raw: Option<String>,
    tint: Option<&[String; 2]>,
) -> MomentsSceneView {
    let perf = compute_perf(store);
    let (live_background, _) = read_desktop_scene_flags(store);
    let live = !perf.light;
    let animate = live && live_background;
    let (primary, secondary) = match tint {
        Some([a, b]) => (a.clone(), b.clone()),
        None => (DEFAULT_A.to_owned(), DEFAULT_B.to_owned()),
    };
    MomentsSceneView {
        live,
        animate,
        cover_raw,
        primary,
        secondary,
    }
}
