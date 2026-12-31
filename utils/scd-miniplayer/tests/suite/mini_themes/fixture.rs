use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use sc_i18n::Lang;
use scd_miniplayer::{
    MiniPlayerGameLook, MiniPlayerMode, MiniPlayerModel, MiniTrack, QualityBadge, RepeatMode,
    UpNextTrack, fallback_waveform_bars, resolve_theme_palette,
};
use scd_native_ui::{ThemeMode, ThemeTokens};
use scd_paint::{Color, FontFamily, InteractionState, Renderer, Scene};
use scd_settings::{InterfaceFont, PerfMode};
use scd_themes::fonts::FontSlice;
use scd_themes::look::{LookSlice, ResolvedScheme};
use scd_themes::mini_player::{LoadedMiniPlayerTheme, load_validated_mini_player};

pub(crate) fn themes_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("themes")
}

pub(crate) fn load_builtin(id: &str) -> (LookSlice, LoadedMiniPlayerTheme) {
    let dir = themes_root().join(id);
    let meta: serde_json::Value =
        serde_json::from_slice(&fs::read(dir.join("theme.json")).unwrap()).unwrap();
    let scheme = match meta["scheme"].as_str() {
        Some("white") => ResolvedScheme::White,
        _ => ResolvedScheme::Dark,
    };
    let look = LookSlice {
        scheme,
        preset: Default::default(),
        perf_mode: PerfMode::Beauty,
        accent: meta["accent"].as_str().unwrap_or("#ff5500").to_owned(),
        bg: meta["background"].as_str().unwrap_or("#14151c").to_owned(),
        from_theme: Some(id.to_owned()),
        vars: Default::default(),
    };
    let raw = fs::read(dir.join("mini-player.json")).unwrap();
    let loaded = load_validated_mini_player(id.to_owned(), "hash".to_owned(), 1, &raw, |name| {
        fs::read(dir.join("assets").join(name)).ok()
    })
    .unwrap_or_else(|e| panic!("{id}: {e}"));
    (look, loaded)
}

pub(crate) fn sample_model(
    look: &LookSlice,
    mode: MiniPlayerMode,
    game_look: MiniPlayerGameLook,
    playing: bool,
) -> MiniPlayerModel {
    MiniPlayerModel {
        lang: Lang::En,
        logged_in: true,
        offline: false,
        mode,
        game_look,
        game_animations: false,
        click_through: false,
        hide_click_through_border: false,
        click_through_hotkey: "Alt+Shift+L".to_owned(),
        on_top_available: true,
        on_top_unavailable_reason: None,
        show_remaining: false,
        shuffle: false,
        repeat: RepeatMode::Off,
        volume: 80,
        volume_boost_200: false,
        karaoke_enabled: false,
        lyric_line: None,
        track: Some(MiniTrack {
            urn: "soundcloud:tracks:test".to_owned(),
            title: "Pink Lemonade".to_owned(),
            artist: "Kero Kero Bonito".to_owned(),
            cover_url: None,
            is_local: false,
            playing,
            loading: false,
            liked: true,
            superliked: false,
            disliked: false,
            position_sec: 102.0,
            duration_sec: 258.0,
            rate: 1.0,
            ab_loop: None,
            quality: Some(QualityBadge::Accent("HQ".to_owned())),
            waveform_bars: fallback_waveform_bars("pink-lemonade", 48),
        }),
        up_next: Some(UpNextTrack {
            urn: "soundcloud:tracks:next".to_owned(),
            title: "Flamingo".to_owned(),
            artist: "Kero Kero Bonito".to_owned(),
            cover_url: None,
            is_loop: false,
            queue_index: Some(1),
        }),
        up_next_count: 1,
        aura_color: Color::from_hex(&look.accent).ok(),
        aura_secondary: Some(Color::rgb(138, 188, 255)),
        opacity: Some(0.88),
        stock_opacity: 0.88,
        solid: false,
        perf_mode: PerfMode::Beauty,
        look: look.clone(),
        font: FontSlice {
            font: InterfaceFont::System,
            family: String::new(),
            stack: String::new(),
            custom_name: String::new(),
            custom_file: String::new(),
            custom_url: None,
            overridden_by_theme: None,
        },
        active_theme_id: look.from_theme.clone(),
    }
}

pub(crate) fn build_tokens(look: &LookSlice, font: &FontSlice) -> ThemeTokens {
    ThemeTokens::from_look(look, font, FontFamily::SansSerif, ThemeMode::Translucent)
}

pub(crate) fn render_pixels(
    renderer: &mut Renderer,
    scene: &Scene,
    tokens: &ThemeTokens,
    model: &MiniPlayerModel,
    loaded: Option<&LoadedMiniPlayerTheme>,
    elapsed: Duration,
    state: &InteractionState,
) -> Vec<u8> {
    renderer.invalidate();
    let pal = resolve_theme_palette(tokens, model, loaded.map(|l| &l.theme));
    renderer.render(scene, &pal, elapsed, state).unwrap();
    renderer.encode_png().unwrap()
}
