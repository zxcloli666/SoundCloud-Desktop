mod contact;
#[path = "../../src/bin/scd-miniplayer-preview/fixture.rs"]
mod fixture;

use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use scd_miniplayer::{
    MiniPlayerBuildOptions, MiniPlayerGameLook, MiniPlayerMode, SlotId, build_miniplayer_scene,
    register_theme_assets, resolve_theme_palette,
};
use scd_native_ui::{FontLoader, ThemeMode, ThemeTokens, register_icons};
use scd_paint::{InteractionState, LayerId, Renderer};
use scd_themes::mini_player::{MINI_PLAYER_FILE_NAME, load_validated_mini_player};

use crate::contact::build_contact_sheet;
use crate::fixture::{
    COVER_MAIN_SVG, COVER_UPNEXT_SVG, load_dist_fonts, preview_model, read_theme_meta,
};

const THEMES: &[&str] = &[
    "bonbon",
    "carbon",
    "midnight",
    "night-flight",
    "sugar-cloud",
];

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 5 {
        eprintln!(
            "usage: render_theme_goldens <out_dir> <themes_dir> <mockup_png> <ui_dist_assets_dir>"
        );
        std::process::exit(2);
    }
    let out_dir = PathBuf::from(&args[1]);
    let themes_dir = PathBuf::from(&args[2]);
    let mockup_png = PathBuf::from(&args[3]);
    let dist_assets = PathBuf::from(&args[4]);
    fs::create_dir_all(&out_dir).expect("create out_dir");

    let bundled = Arc::new(move |prefix: &str| load_dist_fonts(&dist_assets, prefix));
    let mut fonts = FontLoader::new(Some(bundled));
    let mut renderer = Renderer::new();
    register_icons(renderer.cache());
    renderer
        .cache()
        .insert_svg("golden-cover", COVER_MAIN_SVG)
        .expect("cover");
    renderer
        .cache()
        .insert_svg("golden-upnext", COVER_UPNEXT_SVG)
        .expect("upnext");

    let play_id = LayerId(SlotId::Play.as_str().to_owned());
    let idle = InteractionState::default();
    let hover = InteractionState {
        hovered: Some(play_id.clone()),
        pressed: None,
    };
    let pressed = InteractionState {
        hovered: Some(play_id.clone()),
        pressed: Some(play_id),
    };

    for &id in THEMES {
        let dir = themes_dir.join(id);
        let meta = read_theme_meta(&dir).expect(id);
        let raw = fs::read(dir.join(MINI_PLAYER_FILE_NAME)).expect(id);
        let loaded = load_validated_mini_player(id.to_owned(), "golden".to_owned(), 1, &raw, |n| {
            fs::read(dir.join("assets").join(n)).ok()
        })
        .unwrap_or_else(|e| panic!("{id}: {e}"));
        let prefix = format!("gold:{id}:");
        let _ = register_theme_assets(renderer.cache(), &loaded, &prefix);

        let variants = [
            (
                "normal",
                MiniPlayerMode::Normal,
                MiniPlayerGameLook::Compact,
                &idle,
            ),
            (
                "game-compact",
                MiniPlayerMode::Game,
                MiniPlayerGameLook::Compact,
                &idle,
            ),
            (
                "game-full",
                MiniPlayerMode::Game,
                MiniPlayerGameLook::Full,
                &idle,
            ),
            (
                "play-hover",
                MiniPlayerMode::Normal,
                MiniPlayerGameLook::Compact,
                &hover,
            ),
            (
                "play-pressed",
                MiniPlayerMode::Normal,
                MiniPlayerGameLook::Compact,
                &pressed,
            ),
        ];

        for (label, mode, game_look, state) in variants {
            let model = preview_model(&meta, mode, game_look);
            let family = fonts.sync_from_theme(renderer.fonts(), &model.font, &[], None);
            let tokens =
                ThemeTokens::from_look(&model.look, &model.font, family, ThemeMode::Translucent);
            let opts = MiniPlayerBuildOptions {
                scale: 2.0,
                cover_key: Some("golden-cover"),
                cover_is_svg: true,
                upnext_cover_key: Some("golden-upnext"),
                upnext_cover_is_svg: true,
                focused: None,
                focus_visible: false,
                volume_hovered: false,
                is_macos: true,
                layout_override: None,
                theme: Some(&loaded),
                asset_prefix: Some(&prefix),
            };
            let (scene, geom) = build_miniplayer_scene(&model, &tokens, &opts);
            let pal = resolve_theme_palette(&tokens, &model, Some(&loaded.theme));
            renderer.invalidate();
            renderer
                .render(&scene, &pal, Duration::ZERO, state)
                .expect("render");
            let png = renderer.encode_png().expect("encode");
            let dest = out_dir.join(format!("{id}-{label}.png"));
            fs::write(&dest, png).expect("write");
            println!("wrote {} ({}x{})", dest.display(), geom.width, geom.height);
        }
    }

    build_contact_sheet(&out_dir, &mockup_png, THEMES);
}
