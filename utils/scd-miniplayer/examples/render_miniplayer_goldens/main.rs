mod cases;
mod contact;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use sc_i18n::Lang;
use scd_miniplayer::{MiniPlayerBuildOptions, MiniPlayerModel, build_miniplayer_scene};
use scd_native_ui::{FontLoader, ThemeMode, ThemeTokens, register_icons};
use scd_paint::{InteractionState, Renderer};

use crate::cases::{
    bonbon_colors, bonbon_font, bonbon_look, click_through_compact, click_through_full,
    default_look, game_compact, game_full, gnome_no_ontop, long_ru_title, normal_playing,
    nothing_playing, system_font,
};
use crate::contact::build_contact_sheet;

struct Shot {
    name: &'static str,
    model: MiniPlayerModel,
    bonbon: bool,
    is_macos: bool,
    cover: Option<&'static str>,
    upnext_cover: Option<&'static str>,
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 4 {
        eprintln!("usage: render_miniplayer_goldens <out_dir> <mockups_dir> <ui_dist_assets_dir>");
        std::process::exit(2);
    }
    let out_dir = PathBuf::from(&args[1]);
    let mockups_dir = PathBuf::from(&args[2]);
    let dist_assets = PathBuf::from(&args[3]);
    let assets_dir = mockups_dir.join("assets");
    fs::create_dir_all(&out_dir).expect("create out_dir");

    let bundled = Arc::new(move |prefix: &str| load_dist_fonts(&dist_assets, prefix));
    let mut renderer = Renderer::new();
    register_icons(renderer.cache());

    for (key, file) in [
        ("cover-nightcall", "cover-nightcall.svg"),
        ("cover-resonance", "cover-resonance.svg"),
        ("cover-flamingo", "cover-flamingo.svg"),
    ] {
        let raw = fs::read(assets_dir.join(file)).expect(file);
        renderer.cache().insert_svg(key, &raw).expect(file);
    }

    let mut fonts = FontLoader::new(Some(bundled));
    let dark_font = system_font();
    let dark_fam = fonts.sync_from_theme(renderer.fonts(), &dark_font, &[], None);
    let dark_tokens = ThemeTokens::from_look(
        &default_look(),
        &dark_font,
        dark_fam,
        ThemeMode::Translucent,
    );

    let b_font = bonbon_font();
    let nunito_path = assets_dir.join("fonts/nunito-latin.woff2");
    if nunito_path.is_file() {
        let _ = fonts.load_file(renderer.fonts(), &nunito_path);
    }
    let b_fam = fonts.sync_from_theme(renderer.fonts(), &b_font, &[], None);
    let bonbon_tokens =
        ThemeTokens::from_look(&bonbon_look(), &b_font, b_fam, ThemeMode::Translucent);

    let shots = build_shots();
    for shot in &shots {
        let tokens = if shot.bonbon {
            &bonbon_tokens
        } else {
            &dark_tokens
        };
        let opts = MiniPlayerBuildOptions {
            scale: 2.0,
            cover_key: shot.cover,
            cover_is_svg: shot.cover.is_some(),
            upnext_cover_key: shot.upnext_cover,
            upnext_cover_is_svg: shot.upnext_cover.is_some(),
            focused: None,
            focus_visible: false,
            volume_hovered: false,
            is_macos: shot.is_macos,
            layout_override: None,
            theme: None,
            asset_prefix: None,
        };
        let (scene, geom) = build_miniplayer_scene(&shot.model, tokens, &opts);
        renderer.invalidate();
        let pal = tokens.to_palette();
        let _ = renderer
            .render(&scene, &pal, Duration::ZERO, &InteractionState::default())
            .expect("render golden");
        let png = renderer.encode_png().expect("encode png");
        let dest = out_dir.join(shot.name);
        fs::write(&dest, png).expect("write png");
        println!("wrote {} ({}x{})", dest.display(), geom.width, geom.height);
    }

    build_contact_sheet(&out_dir, &mockups_dir);
}

fn shot(
    name: &'static str,
    model: MiniPlayerModel,
    cover: Option<&'static str>,
    upnext_cover: Option<&'static str>,
) -> Shot {
    Shot {
        name,
        model,
        bonbon: false,
        is_macos: false,
        cover,
        upnext_cover,
    }
}

fn build_shots() -> Vec<Shot> {
    let mut mac_ct = shot(
        "click-through-macos.png",
        click_through_compact(Lang::En),
        Some("cover-nightcall"),
        None,
    );
    mac_ct.is_macos = true;
    let mut bonbon = shot(
        "bonbon-colors.png",
        bonbon_colors(),
        Some("cover-flamingo"),
        Some("cover-resonance"),
    );
    bonbon.bonbon = true;

    vec![
        shot(
            "normal.png",
            normal_playing(Lang::En),
            Some("cover-nightcall"),
            Some("cover-resonance"),
        ),
        shot(
            "game-compact.png",
            game_compact(Lang::En),
            Some("cover-nightcall"),
            None,
        ),
        shot(
            "game-full.png",
            game_full(Lang::En),
            Some("cover-nightcall"),
            Some("cover-resonance"),
        ),
        shot(
            "click-through.png",
            click_through_compact(Lang::En),
            Some("cover-nightcall"),
            None,
        ),
        shot(
            "click-through-full.png",
            click_through_full(Lang::En),
            Some("cover-nightcall"),
            Some("cover-resonance"),
        ),
        shot(
            "click-through-ru.png",
            click_through_compact(Lang::Ru),
            Some("cover-nightcall"),
            None,
        ),
        shot(
            "click-through-full-ru.png",
            click_through_full(Lang::Ru),
            Some("cover-nightcall"),
            Some("cover-resonance"),
        ),
        mac_ct,
        shot("nothing-playing.png", nothing_playing(Lang::En), None, None),
        shot(
            "long-ru-title.png",
            long_ru_title(),
            Some("cover-nightcall"),
            Some("cover-resonance"),
        ),
        shot(
            "en.png",
            normal_playing(Lang::En),
            Some("cover-nightcall"),
            Some("cover-resonance"),
        ),
        shot(
            "ru.png",
            normal_playing(Lang::Ru),
            Some("cover-nightcall"),
            Some("cover-resonance"),
        ),
        shot(
            "game-compact-ru.png",
            game_compact(Lang::Ru),
            Some("cover-nightcall"),
            None,
        ),
        shot(
            "gnome-no-ontop.png",
            gnome_no_ontop(Lang::En),
            Some("cover-nightcall"),
            None,
        ),
        bonbon,
    ]
}

fn load_dist_fonts(dir: &Path, prefix: &str) -> Vec<Vec<u8>> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut paths: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with(prefix) && n.ends_with(".woff2"))
        })
        .collect();
    paths.sort();
    paths.into_iter().filter_map(|p| fs::read(p).ok()).collect()
}
