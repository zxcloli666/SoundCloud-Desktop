use image::{ImageFormat, Rgba, RgbaImage};
use sc_i18n::Lang;
use scd_native_ui::{
    CoverLoader, FocusGroup, FocusOutcome, FocusState, FontLoader, ThemeMode, ThemeTokens,
    decode_and_downscale_cover, decode_font_bytes, format_countdown, format_duration,
    format_short_date, sized_cover_url, t,
};
use scd_paint::{Color, FontFamily, FontRegistry, ImageCache, LayerId};
use scd_settings::InterfaceFont;
use scd_surface::KeyCode;
use scd_themes::fonts::FontSlice;
use scd_themes::look::{LookSlice, ResolvedScheme};

fn sample_bonbon_look() -> (LookSlice, FontSlice) {
    let look = LookSlice {
        scheme: ResolvedScheme::White,
        preset: Default::default(),
        perf_mode: Default::default(),
        accent: "#c0256a".to_owned(),
        bg: "#fff7fb".to_owned(),
        from_theme: Some("Bonbon".to_owned()),
        vars: Default::default(),
    };
    let font = FontSlice {
        font: InterfaceFont::Nunito,
        family: "\"Nunito Variable\", \"Nunito\"".to_owned(),
        stack: String::new(),
        custom_name: String::new(),
        custom_file: String::new(),
        custom_url: None,
        overridden_by_theme: Some("Bonbon".to_owned()),
    };
    (look, font)
}

#[test]
fn theme_tokens_derive_dark_and_light_schemes() {
    let dark = ThemeTokens::default_dark(ThemeMode::Translucent);
    assert!(dark.is_dark);
    assert_eq!(dark.accent, Color::rgb(255, 85, 0));
    assert_eq!(dark.shell_bg, Color::rgba(32, 33, 38, 204));
    assert!(dark.play_shadow.is_none());

    let (look, font) = sample_bonbon_look();
    let light = ThemeTokens::from_look(
        &look,
        &font,
        FontFamily::Named("Nunito".to_owned()),
        ThemeMode::Translucent,
    );
    assert!(!light.is_dark);
    assert_eq!(light.accent, Color::rgb(192, 37, 106));
    assert_eq!(light.shell_bg, Color::rgba(255, 247, 251, 224));
    assert_eq!(light.seg_active_fg, light.accent);
    assert!(light.play_shadow.is_some());
    assert_eq!(light.weights.semibold.0, 800);
}

#[test]
fn woff2_font_decodes_and_loads_into_registry() {
    let path = "/Users/loli/Developer/SoundCloud/.desktop-rewrite/mockups/native/assets/fonts/nunito-latin.woff2";
    let Ok(raw) = std::fs::read(path) else {
        return;
    };
    let sfnt = decode_font_bytes(&raw).expect("woff2 should decode to sfnt");
    assert!(sfnt.len() > 1024);
    let mut fonts = FontRegistry::empty();
    let mut loader = FontLoader::default();
    let fam = loader
        .load_raw_bytes(&mut fonts, &raw)
        .expect("font family should register");
    assert!(fam.to_ascii_lowercase().contains("nunito"));
    let second = loader.load_raw_bytes(&mut fonts, &raw);
    assert_eq!(second.as_deref(), Some(fam.as_str()));
}

#[test]
fn cover_downscales_to_drawn_size_and_evicts_lru() {
    let img = RgbaImage::from_pixel(256, 128, Rgba([220, 80, 40, 255]));
    let mut png = Vec::new();
    img.write_to(&mut std::io::Cursor::new(&mut png), ImageFormat::Png)
        .unwrap();

    let (w, h, rgba) = decode_and_downscale_cover(&png, 84, 84).expect("downscale");
    assert_eq!((w, h), (84, 84));
    assert_eq!(rgba.len(), 84 * 84 * 4);

    assert_eq!(
        sized_cover_url(
            "https://i1.sndcdn.com/artworks-abc-large.jpg?t=1",
            "t200x200"
        ),
        "https://i1.sndcdn.com/artworks-abc-t200x200.jpg?t=1"
    );

    let mut cache = ImageCache::default();
    let mut loader = CoverLoader::new(None, None, None, 4);
    for idx in 0..6 {
        loader
            .insert_static_cover(&mut cache, format!("k{idx}"), &png, (42, 42))
            .expect("insert");
    }
    assert_eq!(cache.key_revision("k0"), 0);
    assert_eq!(cache.key_revision("k1"), 0);
    assert_ne!(cache.key_revision("k5"), 0);
}

#[test]
fn i18n_formats_all_locales_and_dates() {
    for lang in Lang::ALL {
        for key in [
            "tray.open",
            "tray.star_expired",
            "tray.quality",
            "tray.activity_downloads",
            "tray.nothing_playing",
        ] {
            let val = t(lang, key);
            assert!(
                !val.is_empty() && val != key,
                "missing key {key} for {lang}"
            );
        }
    }
    assert_eq!(format_duration(102.0), "1:42");
    assert_eq!(format_duration(3725.0), "1:02:05");
    assert_eq!(format_countdown(1455), "24:15");
    let jan_6_2027_ms = 1_799_236_800_000u64;
    assert_eq!(format_short_date(Lang::En, jan_6_2027_ms), "Jan 6");
    assert_eq!(format_short_date(Lang::Ru, jan_6_2027_ms), "6 янв.");
}

#[test]
fn focus_traversal_moves_groups_rows_and_activates() {
    let groups = vec![
        FocusGroup::Single(LayerId::from("open")),
        FocusGroup::Row(vec![
            LayerId::from("prev"),
            LayerId::from("play"),
            LayerId::from("next"),
        ]),
        FocusGroup::Single(LayerId::from("quit")),
    ];
    let mut focus = FocusState::default();
    assert_eq!(
        focus.handle_key(KeyCode::ArrowDown, false, &groups),
        FocusOutcome::Moved(LayerId::from("open"))
    );
    assert_eq!(
        focus.handle_key(KeyCode::ArrowDown, false, &groups),
        FocusOutcome::Moved(LayerId::from("prev"))
    );
    assert_eq!(
        focus.handle_key(KeyCode::ArrowRight, false, &groups),
        FocusOutcome::Moved(LayerId::from("play"))
    );
    assert_eq!(
        focus.handle_key(KeyCode::Enter, false, &groups),
        FocusOutcome::Activate(LayerId::from("play"))
    );
    assert_eq!(
        focus.handle_key(KeyCode::Tab, true, &groups),
        FocusOutcome::Moved(LayerId::from("prev"))
    );
    assert_eq!(
        focus.handle_key(KeyCode::Escape, false, &groups),
        FocusOutcome::Escape
    );
}
