use std::fs;
use std::path::Path;

use scd_miniplayer::{MiniPlayerGameLook, MiniPlayerMode};
use scd_settings::{InterfaceFont, PerfMode};
use scd_themes::LoadedMiniPlayerTheme;
use scd_themes::look::ResolvedScheme;
use scd_themes::mini_player::{MINI_PLAYER_FILE_NAME, load_validated_mini_player};

use crate::fixture::{ThemeMeta, read_theme_meta};

pub(crate) struct BenchCase {
    pub name: &'static str,
    pub theme_id: Option<&'static str>,
    pub strip_decor_anims: bool,
    pub mode: MiniPlayerMode,
    pub game_look: MiniPlayerGameLook,
    pub playing: bool,
    pub perf_mode: PerfMode,
}

pub(crate) fn all_cases() -> Vec<BenchCase> {
    let (norm, game) = (MiniPlayerMode::Normal, MiniPlayerMode::Game);
    let (full, compact) = (MiniPlayerGameLook::Full, MiniPlayerGameLook::Compact);
    let (beauty, light) = (PerfMode::Beauty, PerfMode::Light);
    let rows = [
        (
            "bonbon-normal-anim-on",
            Some("bonbon"),
            false,
            norm,
            full,
            true,
            beauty,
        ),
        (
            "bonbon-normal-decor-off",
            Some("bonbon"),
            true,
            norm,
            full,
            true,
            beauty,
        ),
        (
            "bonbon-normal-anim-off",
            Some("bonbon"),
            false,
            norm,
            full,
            true,
            light,
        ),
        ("default-normal", None, false, norm, full, true, beauty),
        (
            "sugar-cloud-normal",
            Some("sugar-cloud"),
            false,
            norm,
            full,
            true,
            beauty,
        ),
        (
            "bonbon-game-compact-playing",
            Some("bonbon"),
            false,
            game,
            compact,
            true,
            beauty,
        ),
        (
            "bonbon-game-compact-paused",
            Some("bonbon"),
            false,
            game,
            compact,
            false,
            beauty,
        ),
    ];
    rows.into_iter()
        .map(
            |(name, theme_id, strip_decor_anims, mode, game_look, playing, perf_mode)| BenchCase {
                name,
                theme_id,
                strip_decor_anims,
                mode,
                game_look,
                playing,
                perf_mode,
            },
        )
        .collect()
}

fn strip_animations(val: &mut serde_json::Value) {
    match val {
        serde_json::Value::Array(items) => items.iter_mut().for_each(strip_animations),
        serde_json::Value::Object(map) => {
            map.remove("animations");
            map.values_mut().for_each(strip_animations);
        }
        _ => {}
    }
}

pub(crate) fn load_case_theme(
    themes_dir: &Path,
    theme_id: Option<&str>,
    strip_decor_anims: bool,
) -> (ThemeMeta, Option<LoadedMiniPlayerTheme>) {
    let Some(id) = theme_id else {
        return (
            ThemeMeta {
                id: "default".to_owned(),
                accent: "#ff5500".to_owned(),
                background: "#121318".to_owned(),
                scheme: ResolvedScheme::Dark,
                font: InterfaceFont::Inter,
            },
            None,
        );
    };
    let dir = themes_dir.join(id);
    let meta = read_theme_meta(&dir).expect("read theme.json");
    let mut raw = fs::read(dir.join(MINI_PLAYER_FILE_NAME)).expect("read mini-player.json");
    if strip_decor_anims {
        let mut parsed: serde_json::Value = serde_json::from_slice(&raw).expect("parse json");
        strip_animations(&mut parsed);
        raw = serde_json::to_vec(&parsed).expect("serialize stripped json");
    }
    let assets_dir = dir.join("assets");
    let loaded = load_validated_mini_player(id.to_owned(), "bench".to_owned(), 1, &raw, |name| {
        fs::read(assets_dir.join(name)).ok()
    })
    .expect("validate theme");
    (meta, Some(loaded))
}
