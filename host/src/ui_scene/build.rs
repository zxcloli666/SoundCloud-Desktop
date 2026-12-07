use sc_app::Store;
use sc_palette::CurrentPalette;
use scd_boot::RENDER_MODE_KEY;
use scd_settings::DesktopSettings;
use scd_themes::LOOK_KEY;
use serde_json::Value;

use super::types::{
    AmbientSceneView, DEFAULT_A, DEFAULT_B, DEFAULT_C, DeckSceneMotion, DeckSceneView,
    GlowSceneView, MomentsSceneView,
};
use crate::ui_perf::compute_perf;
use crate::ui_shell::UI_SHELL_KEY;

const PLAYER_NOW_KEY: &str = "player.now";

pub(crate) fn is_relevant(key: &str, store: &Store) -> bool {
    if key == LOOK_KEY
        || key == RENDER_MODE_KEY
        || key == scd_settings::SLICE_KEY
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
        .and_then(|s| s.value.get("lyricsOpen").and_then(Value::as_bool))
        .unwrap_or(false)
}

fn rgb_css(c: [u8; 3]) -> String {
    format!("rgb({} {} {})", c[0], c[1], c[2])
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
    let (live_background, cover_tint) = read_desktop_scene_flags(store);
    let (a, b, c) = match read_palette(store).and_then(|p| p.cover) {
        Some(cover) => (
            rgb_css(cover.tint_primary),
            rgb_css(cover.tint_secondary),
            rgb_css(cover.primary),
        ),
        None => (
            DEFAULT_A.to_owned(),
            DEFAULT_B.to_owned(),
            DEFAULT_C.to_owned(),
        ),
    };
    GlowSceneView {
        live: cover_tint && !perf.light,
        animate: !perf.light,
        drift: live_background && perf.glow,
        a,
        b,
        c,
    }
}

pub fn build_ambient(store: &Store) -> AmbientSceneView {
    let perf = compute_perf(store);
    let (live_background, _) = read_desktop_scene_flags(store);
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
    let live = live_background && perf.glow && cover_raw.is_some();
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
