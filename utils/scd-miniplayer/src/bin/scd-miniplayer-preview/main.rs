mod fixture;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::exit;
use std::sync::Arc;
use std::time::Duration;

use scd_miniplayer::{
    MiniPlayerBuildOptions, MiniPlayerGameLook, MiniPlayerMode, build_miniplayer_scene,
    register_theme_assets, resolve_theme_palette,
};
use scd_native_ui::{FontLoader, ThemeMode, ThemeTokens, register_icons};
use scd_paint::{InteractionState, Renderer};
use scd_themes::LoadedMiniPlayerTheme;
use scd_themes::look::ResolvedScheme;
use scd_themes::mini_player::{
    MINI_PLAYER_FILE_NAME, MINI_PREVIEW_GAME_NAME, MINI_PREVIEW_NORMAL_NAME,
    load_validated_mini_player,
};

use crate::fixture::{
    COVER_MAIN_SVG, COVER_UPNEXT_SVG, ThemeMeta, frame_with_backdrop, load_dist_fonts,
    preview_model, read_theme_meta,
};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() || args.iter().any(|a| a == "--help" || a == "-h") {
        eprintln!(
            "usage:\n  scd-miniplayer-preview <theme-dir> [--out <dir>] [--fonts <dir>] [--scale <f32>]\n  scd-miniplayer-preview --all <themes-root> [--fonts <dir>] [--scale <f32>]"
        );
        exit(2);
    }

    let mut all_root: Option<PathBuf> = None;
    let mut theme_dir: Option<PathBuf> = None;
    let mut out_override: Option<PathBuf> = None;
    let mut fonts_dir: Option<PathBuf> = None;
    let mut scale: f32 = 1.5;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--all" => {
                i += 1;
                all_root = args.get(i).map(PathBuf::from);
            }
            "--out" => {
                i += 1;
                out_override = args.get(i).map(PathBuf::from);
            }
            "--fonts" => {
                i += 1;
                fonts_dir = args.get(i).map(PathBuf::from);
            }
            "--scale" => {
                i += 1;
                scale = args
                    .get(i)
                    .and_then(|s| s.parse::<f32>().ok())
                    .unwrap_or(1.5)
                    .clamp(1.0, 2.0);
            }
            other if theme_dir.is_none() => theme_dir = Some(PathBuf::from(other)),
            other => {
                eprintln!("unknown arg: {other}");
                exit(2);
            }
        }
        i += 1;
    }

    let dirs: Vec<PathBuf> = if let Some(root) = all_root {
        let mut found = Vec::new();
        let entries = fs::read_dir(&root).unwrap_or_else(|e| {
            eprintln!("cannot read {}: {e}", root.display());
            exit(1);
        });
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() && p.join("theme.json").is_file() {
                found.push(p);
            }
        }
        found.sort();
        found
    } else if let Some(dir) = theme_dir {
        vec![dir]
    } else {
        eprintln!("missing theme dir");
        exit(2);
    };

    let resolved_fonts = fonts_dir.or_else(guess_fonts_dir);
    for dir in dirs {
        let dest = out_override.as_deref().unwrap_or(dir.as_path());
        if let Err(err) = render_theme_previews(&dir, dest, resolved_fonts.as_deref(), scale) {
            eprintln!("{}: {err}", dir.display());
            exit(1);
        }
    }
}

fn guess_fonts_dir() -> Option<PathBuf> {
    let cwd = std::env::current_dir().ok()?;
    for rel in ["ui/dist/assets", "../ui/dist/assets"] {
        let candidate = cwd.join(rel);
        if candidate.is_dir() {
            return Some(candidate);
        }
    }
    None
}

fn load_optional_theme(dir: &Path, id: &str) -> Result<Option<LoadedMiniPlayerTheme>, String> {
    let mp_path = dir.join(MINI_PLAYER_FILE_NAME);
    if !mp_path.is_file() {
        return Ok(None);
    }
    let bytes =
        fs::read(&mp_path).map_err(|e| format!("cannot read {MINI_PLAYER_FILE_NAME}: {e}"))?;
    let assets_dir = dir.join("assets");
    let loaded =
        load_validated_mini_player(id.to_owned(), "preview".to_owned(), 1, &bytes, |name| {
            fs::read(assets_dir.join(name)).ok()
        })?;
    Ok(Some(loaded))
}

fn render_theme_previews(
    dir: &Path,
    out_dir: &Path,
    fonts_dir: Option<&Path>,
    scale: f32,
) -> Result<(), String> {
    let meta = read_theme_meta(dir)?;
    let loaded = load_optional_theme(dir, &meta.id)?;
    fs::create_dir_all(out_dir).map_err(|e| format!("mkdir failed: {e}"))?;

    let mut renderer = Renderer::new();
    register_icons(renderer.cache());
    renderer
        .cache()
        .insert_svg("preview-cover", COVER_MAIN_SVG)
        .map_err(|e| e.to_string())?;
    renderer
        .cache()
        .insert_svg("preview-upnext", COVER_UPNEXT_SVG)
        .map_err(|e| e.to_string())?;

    let prefix = "mp-prev:";
    if let Some(t) = &loaded {
        let _ = register_theme_assets(renderer.cache(), t, prefix);
    }

    let font_dir_owned = fonts_dir.map(Path::to_path_buf);
    let mut fonts = FontLoader::new(font_dir_owned.map(|d| {
        Arc::new(move |p: &str| load_dist_fonts(&d, p))
            as Arc<dyn Fn(&str) -> Vec<Vec<u8>> + Send + Sync>
    }));

    render_one(
        &mut renderer,
        &mut fonts,
        &meta,
        loaded.as_ref(),
        prefix,
        MiniPlayerMode::Normal,
        MiniPlayerGameLook::Compact,
        scale,
        &out_dir.join(MINI_PREVIEW_NORMAL_NAME),
    )?;
    render_one(
        &mut renderer,
        &mut fonts,
        &meta,
        loaded.as_ref(),
        prefix,
        MiniPlayerMode::Game,
        MiniPlayerGameLook::Compact,
        scale,
        &out_dir.join(MINI_PREVIEW_GAME_NAME),
    )?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn render_one(
    renderer: &mut Renderer,
    fonts: &mut FontLoader,
    meta: &ThemeMeta,
    loaded: Option<&LoadedMiniPlayerTheme>,
    prefix: &str,
    mode: MiniPlayerMode,
    look_mode: MiniPlayerGameLook,
    scale: f32,
    dest: &Path,
) -> Result<(), String> {
    let model = preview_model(meta, mode, look_mode);
    let family = fonts.sync_from_theme(renderer.fonts(), &model.font, &[], None);
    let tokens = ThemeTokens::from_look(&model.look, &model.font, family, ThemeMode::Translucent);
    let opts = MiniPlayerBuildOptions {
        scale,
        cover_key: Some("preview-cover"),
        cover_is_svg: true,
        upnext_cover_key: Some("preview-upnext"),
        upnext_cover_is_svg: true,
        focused: None,
        focus_visible: false,
        volume_hovered: false,
        is_macos: true,
        layout_override: None,
        theme: loaded,
        asset_prefix: Some(prefix),
    };
    let (inner, geom) = build_miniplayer_scene(&model, &tokens, &opts);
    let framed = frame_with_backdrop(
        inner,
        &meta.accent,
        meta.scheme == ResolvedScheme::White,
        scale,
    );
    let pal = resolve_theme_palette(&tokens, &model, loaded.map(|t| &t.theme));

    renderer.invalidate();
    renderer
        .render(&framed, &pal, Duration::ZERO, &InteractionState::default())
        .map_err(|e| format!("render failed: {e}"))?;
    let png = renderer
        .encode_png()
        .map_err(|e| format!("encode_png failed: {e}"))?;
    fs::write(dest, &png).map_err(|e| format!("write {} failed: {e}", dest.display()))?;
    println!(
        "wrote {} ({} bytes, scene {}x{})",
        dest.display(),
        png.len(),
        geom.width,
        geom.height
    );
    Ok(())
}
