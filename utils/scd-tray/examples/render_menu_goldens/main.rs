mod cases;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use sc_i18n::Lang;
use scd_native_ui::{FontLoader, ThemeMode, ThemeTokens, register_icons};
use scd_paint::{InteractionState, Renderer};
use scd_settings::InterfaceFont;
use scd_themes::fonts::FontSlice;
use scd_tray::{MenuBuildOptions, NativeMenuModel, build_menu_scene};

use crate::cases::{
    activities_a_model, activities_b_model, activities_c_model, bonbon_look, default_look,
    nothing_playing_model, playing_model, signed_out_model, star_expired_model,
};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 5 {
        eprintln!(
            "usage: render_menu_goldens <out_dir> <mockup_assets_dir> <bonbon_logo_svg> <ui_dist_assets_dir>"
        );
        std::process::exit(2);
    }
    let out_dir = PathBuf::from(&args[1]);
    let assets_dir = PathBuf::from(&args[2]);
    let bonbon_logo = PathBuf::from(&args[3]);
    let dist_assets = PathBuf::from(&args[4]);
    fs::create_dir_all(&out_dir).expect("create out dir");

    let bundled = Arc::new(move |prefix: &str| load_dist_fonts(&dist_assets, prefix));

    let mut renderer = Renderer::new();
    register_icons(renderer.cache());
    let app_icon = fs::read(assets_dir.join("app-icon.png")).expect("app-icon.png");
    renderer
        .cache()
        .insert_encoded("app-icon", &app_icon)
        .expect("decode app-icon");
    let bonbon_svg = fs::read(&bonbon_logo).expect("bonbon logo.svg");
    renderer
        .cache()
        .insert_svg("bonbon-logo", &bonbon_svg)
        .expect("bonbon logo");
    let nightcall = fs::read(assets_dir.join("cover-nightcall.svg")).expect("cover-nightcall.svg");
    renderer
        .cache()
        .insert_svg("cover-nightcall", &nightcall)
        .expect("cover-nightcall");
    let flamingo = fs::read(assets_dir.join("cover-flamingo.svg")).expect("cover-flamingo.svg");
    renderer
        .cache()
        .insert_svg("cover-flamingo", &flamingo)
        .expect("cover-flamingo");

    let mut fonts = FontLoader::new(Some(bundled));
    let dark_font = FontSlice {
        font: InterfaceFont::System,
        family: String::new(),
        stack: String::new(),
        custom_name: String::new(),
        custom_file: String::new(),
        custom_url: None,
        overridden_by_theme: None,
    };
    let dark_fam = fonts.sync_from_theme(renderer.fonts(), &dark_font, &[], None);
    let dark_tokens = ThemeTokens::from_look(
        &default_look(),
        &dark_font,
        dark_fam,
        ThemeMode::Translucent,
    );

    let bonbon_font = FontSlice {
        font: InterfaceFont::Nunito,
        family: "Nunito".into(),
        stack: "'Nunito', sans-serif".into(),
        custom_name: String::new(),
        custom_file: String::new(),
        custom_url: None,
        overridden_by_theme: Some("bonbon".into()),
    };
    let bonbon_fam = fonts.sync_from_theme(renderer.fonts(), &bonbon_font, &[], None);
    let bonbon_tokens = ThemeTokens::from_look(
        &bonbon_look(),
        &bonbon_font,
        bonbon_fam,
        ThemeMode::Translucent,
    );

    let shots = [
        (
            "default-playing-en.png",
            playing_model(Lang::En, false),
            false,
            Some("cover-nightcall"),
            true,
        ),
        (
            "bonbon-playing-en.png",
            playing_model(Lang::En, true),
            true,
            Some("cover-flamingo"),
            true,
        ),
        (
            "nothing-playing-en.png",
            nothing_playing_model(),
            false,
            None,
            false,
        ),
        ("signed-out-en.png", signed_out_model(), false, None, false),
        (
            "star-expired-uq-locked-en.png",
            star_expired_model(),
            false,
            Some("cover-nightcall"),
            false,
        ),
        (
            "activities-a-en.png",
            activities_a_model(),
            false,
            Some("cover-nightcall"),
            false,
        ),
        (
            "activities-b-en.png",
            activities_b_model(),
            false,
            Some("cover-nightcall"),
            false,
        ),
        (
            "activities-c-en.png",
            activities_c_model(),
            false,
            Some("cover-nightcall"),
            false,
        ),
        (
            "default-playing-ru.png",
            playing_model(Lang::Ru, false),
            false,
            Some("cover-nightcall"),
            true,
        ),
        (
            "bonbon-playing-ru.png",
            playing_model(Lang::Ru, true),
            true,
            Some("cover-flamingo"),
            true,
        ),
    ];

    for (name, model, is_bonbon, cover, hover_mini) in shots {
        let tokens = if is_bonbon {
            &bonbon_tokens
        } else {
            &dark_tokens
        };
        let (icon_key, icon_svg) = if is_bonbon {
            ("bonbon-logo", true)
        } else {
            ("app-icon", false)
        };
        render_one(
            &mut renderer,
            &out_dir,
            name,
            &model,
            tokens,
            icon_key,
            icon_svg,
            cover,
            hover_mini,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn render_one(
    renderer: &mut Renderer,
    out_dir: &Path,
    name: &str,
    model: &NativeMenuModel,
    tokens: &ThemeTokens,
    app_icon_key: &str,
    app_icon_is_svg: bool,
    cover_key: Option<&str>,
    hover_mini_demo: bool,
) {
    let opts = MenuBuildOptions {
        width: 300.0,
        scale: 2.0,
        shell_radius: 16.0,
        app_icon_key: Some(app_icon_key),
        app_icon_is_svg,
        cover_key,
        cover_is_svg: cover_key.is_some(),
        focused: None,
        focus_visible: false,
        hover_mini_demo,
    };
    let (scene, geom) = build_menu_scene(model, tokens, &opts);
    renderer.invalidate();
    let palette = tokens.to_palette();
    let _ = renderer
        .render(
            &scene,
            &palette,
            Duration::ZERO,
            &InteractionState::default(),
        )
        .expect("render golden");
    let png = renderer.encode_png().expect("encode png");
    let dest = out_dir.join(name);
    fs::write(&dest, png).expect("write png");
    println!("wrote {} ({}x{})", dest.display(), geom.width, geom.height);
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
