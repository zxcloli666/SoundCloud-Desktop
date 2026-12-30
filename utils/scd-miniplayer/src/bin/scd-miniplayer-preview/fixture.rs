use std::fs;
use std::path::Path;

use sc_i18n::Lang;
use scd_miniplayer::{
    MiniPlayerGameLook, MiniPlayerMode, MiniPlayerModel, MiniTrack, QualityBadge, RepeatMode,
    UpNextTrack, fallback_waveform_bars,
};
use scd_paint::{
    Color, GradientStop, Layer, LayerKind, LayerStyle, LinearGradient, Paint, Point,
    RadialGradient, Rect, Scene, Transform2D,
};
use scd_settings::{InterfaceFont, PerfMode};
use scd_themes::fonts::FontSlice;
use scd_themes::look::{LookSlice, ResolvedScheme};
use serde_json::Value;

pub const COVER_MAIN_SVG: &[u8] =
    br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 120 120">
  <defs>
    <linearGradient id="g" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#ff6b9d"/>
      <stop offset="52%" stop-color="#8b5cf6"/>
      <stop offset="100%" stop-color="#38bdf8"/>
    </linearGradient>
    <radialGradient id="s" cx="0.72" cy="0.28" r="0.55">
      <stop offset="0%" stop-color="#fff0c2" stop-opacity="0.9"/>
      <stop offset="100%" stop-color="#fff0c2" stop-opacity="0"/>
    </radialGradient>
  </defs>
  <rect width="120" height="120" fill="url(#g)"/>
  <circle cx="84" cy="34" r="38" fill="url(#s)"/>
  <path d="M0 92 Q32 68 62 84 T120 76 L120 120 L0 120 Z" fill="#1b1035" fill-opacity="0.45"/>
</svg>"##;

pub const COVER_UPNEXT_SVG: &[u8] =
    br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
  <defs>
    <linearGradient id="u" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#f472b6"/>
      <stop offset="100%" stop-color="#60a5fa"/>
    </linearGradient>
  </defs>
  <rect width="64" height="64" fill="url(#u)"/>
  <circle cx="44" cy="20" r="14" fill="#ffffff" fill-opacity="0.35"/>
</svg>"##;

pub struct ThemeMeta {
    pub id: String,
    pub accent: String,
    pub background: String,
    pub scheme: ResolvedScheme,
    pub font: InterfaceFont,
}

pub fn read_theme_meta(theme_dir: &Path) -> Result<ThemeMeta, String> {
    let raw = fs::read_to_string(theme_dir.join("theme.json"))
        .map_err(|e| format!("cannot read theme.json: {e}"))?;
    let val: Value = serde_json::from_str(&raw).map_err(|e| format!("bad theme.json: {e}"))?;
    let id = val
        .get("id")
        .and_then(Value::as_str)
        .unwrap_or("theme")
        .to_owned();
    let scheme = match val.get("scheme").and_then(Value::as_str) {
        Some("white") => ResolvedScheme::White,
        _ => ResolvedScheme::Dark,
    };
    let accent = val
        .get("accent")
        .and_then(Value::as_str)
        .unwrap_or("#ff5500")
        .to_owned();
    let background = val
        .get("background")
        .and_then(Value::as_str)
        .unwrap_or(if scheme == ResolvedScheme::White {
            "#fff7fb"
        } else {
            "#08080a"
        })
        .to_owned();
    let font = parse_font(val.get("font").and_then(Value::as_str));
    Ok(ThemeMeta {
        id,
        accent,
        background,
        scheme,
        font,
    })
}

pub fn preview_model(
    meta: &ThemeMeta,
    mode: MiniPlayerMode,
    look_mode: MiniPlayerGameLook,
) -> MiniPlayerModel {
    let aura = Color::from_hex(&meta.accent).ok();
    let font_name = font_family_name(meta.font);
    MiniPlayerModel {
        lang: Lang::En,
        logged_in: true,
        offline: false,
        mode,
        game_look: look_mode,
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
            urn: "soundcloud:tracks:preview".to_owned(),
            title: "Pink Lemonade".to_owned(),
            artist: "Kero Kero Bonito".to_owned(),
            cover_url: None,
            is_local: false,
            playing: true,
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
            urn: "soundcloud:tracks:upnext".to_owned(),
            title: "Flamingo".to_owned(),
            artist: "Kero Kero Bonito".to_owned(),
            cover_url: None,
            is_loop: false,
            queue_index: Some(1),
        }),
        up_next_count: 1,
        aura_color: aura,
        aura_secondary: Some(Color::rgb(138, 188, 255)),
        opacity: Some(0.88),
        stock_opacity: 0.88,
        solid: false,
        perf_mode: PerfMode::Beauty,
        look: LookSlice {
            scheme: meta.scheme,
            preset: Default::default(),
            perf_mode: PerfMode::Beauty,
            accent: meta.accent.clone(),
            bg: meta.background.clone(),
            from_theme: Some(meta.id.clone()),
            vars: Default::default(),
        },
        font: FontSlice {
            font: meta.font,
            family: font_name.to_owned(),
            stack: font_name.to_owned(),
            custom_name: String::new(),
            custom_file: String::new(),
            custom_url: None,
            overridden_by_theme: Some(meta.id.clone()),
        },
        active_theme_id: Some(meta.id.clone()),
    }
}

pub fn load_dist_fonts(dir: &Path, prefix: &str) -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    let Ok(read) = fs::read_dir(dir) else {
        return out;
    };
    let mut paths: Vec<_> = read
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with(prefix) && n.ends_with(".woff2"))
        })
        .collect();
    paths.sort();
    for p in paths {
        if let Ok(bytes) = fs::read(p) {
            out.push(bytes);
        }
    }
    out
}

fn parse_font(raw: Option<&str>) -> InterfaceFont {
    match raw {
        Some("inter") => InterfaceFont::Inter,
        Some("manrope") => InterfaceFont::Manrope,
        Some("onest") => InterfaceFont::Onest,
        Some("golos") => InterfaceFont::Golos,
        Some("montserrat") => InterfaceFont::Montserrat,
        Some("rubik") => InterfaceFont::Rubik,
        Some("nunito") => InterfaceFont::Nunito,
        Some("raleway") => InterfaceFont::Raleway,
        Some("comfortaa") => InterfaceFont::Comfortaa,
        _ => InterfaceFont::System,
    }
}

fn font_family_name(font: InterfaceFont) -> &'static str {
    match font {
        InterfaceFont::Inter => "Inter Variable",
        InterfaceFont::Manrope => "Manrope Variable",
        InterfaceFont::Onest => "Onest Variable",
        InterfaceFont::Golos => "Golos Text Variable",
        InterfaceFont::Montserrat => "Montserrat Variable",
        InterfaceFont::Rubik => "Rubik Variable",
        InterfaceFont::Nunito => "Nunito Variable",
        InterfaceFont::Raleway => "Raleway Variable",
        InterfaceFont::Comfortaa => "Comfortaa Variable",
        InterfaceFont::System | InterfaceFont::Custom => "",
    }
}

#[allow(dead_code)]
pub fn frame_with_backdrop(inner: Scene, accent_hex: &str, light: bool, scale: f32) -> Scene {
    let pad_x = 24.0;
    let pad_y = 20.0;
    let w = inner.size.width + pad_x * 2.0;
    let h = inner.size.height + pad_y * 2.0;
    let accent = Color::from_hex(accent_hex).unwrap_or(Color::rgb(255, 85, 0));
    let (bg_top, bg_bot, glow_a) = if light {
        (Color::rgb(250, 238, 246), Color::rgb(232, 242, 255), 0.22)
    } else {
        (Color::rgb(18, 20, 30), Color::rgb(10, 11, 18), 0.26)
    };
    let mut scene = Scene::new(w, h, scale);
    scene.layers.push(Layer::new(
        "preview-bg",
        LayerKind::Rect {
            rect: Rect::new(0.0, 0.0, w, h),
            fill: Paint::LinearGradient(LinearGradient {
                start: Point::new(0.0, 0.0),
                end: Point::new(1.0, 1.0),
                stops: vec![
                    GradientStop::new(0.0, bg_top),
                    GradientStop::new(1.0, bg_bot),
                ],
            }),
            border: None,
        },
    ));
    scene.layers.push(Layer::new(
        "preview-bg-glow",
        LayerKind::Ellipse {
            rect: Rect::new(-w * 0.1, -h * 0.2, w * 0.85, h * 0.9),
            fill: Paint::RadialGradient(RadialGradient {
                center: Point::new(0.5, 0.5),
                radius: 0.5,
                focal: None,
                stops: vec![
                    GradientStop::new(0.0, accent.with_alpha(glow_a)),
                    GradientStop::new(0.75, Color::TRANSPARENT),
                ],
            }),
            border: None,
        },
    ));
    scene.layers.push(
        Layer::new(
            "preview-stage",
            LayerKind::Group {
                bounds: Some(Rect::new(0.0, 0.0, inner.size.width, inner.size.height)),
                children: inner.layers,
            },
        )
        .with_style(LayerStyle {
            transform: Transform2D {
                translate_x: pad_x,
                translate_y: pad_y,
                ..Transform2D::IDENTITY
            },
            ..LayerStyle::default()
        }),
    );
    scene
}
