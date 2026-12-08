use std::collections::BTreeMap;

use serde_json::{Value, json};

use crate::catalog::{file_url, index_url, local_name, parse_index, pick_description};
use crate::rules::ThemeScheme;

const RAW: &str = "https://raw.githubusercontent.com/zxcloli666/SoundCloud-Desktop";

fn sha(ch: char) -> String {
    std::iter::repeat_n(ch, 64).collect()
}

fn rev(ch: char) -> String {
    std::iter::repeat_n(ch, 40).collect()
}

fn entry(overrides: Value) -> Value {
    let mut base = json!({
        "id": "midnight",
        "rev": rev('a'),
        "name": "Midnight",
        "description": { "ru": "Глубокий синий", "en": "Deep blue" },
        "version": "1.0.0",
        "author": { "name": "SoundCloud Desktop", "github": "zxcloli666" },
        "license": "MIT",
        "accent": "#7aa2ff",
        "background": "#070a12",
        "font": "onest",
        "updated": "2026-10-17T11:58:00Z",
        "hash": sha('b'),
        "size": 9120 + 9222,
        "preview": { "path": "preview.webp", "sha256": sha('c'), "size": 151_000, "width": 1280, "height": 800 },
        "css": { "path": "theme.css", "sha256": sha('d'), "size": 9120 },
        "assets": [{ "path": "assets/stars.svg", "sha256": sha('e'), "size": 9222 }]
    });
    if let (Some(dst), Some(src)) = (base.as_object_mut(), overrides.as_object()) {
        for (k, v) in src {
            dst.insert(k.clone(), v.clone());
        }
    }
    base
}

fn index(themes: Vec<Value>, overrides: Value) -> Value {
    let mut base = json!({
        "schema": 1,
        "generated": "2026-10-17T12:00:00Z",
        "rev": rev('f'),
        "themes": themes,
        "revoked": [{ "id": "old-theme", "hash": sha('9') }]
    });
    if let (Some(dst), Some(src)) = (base.as_object_mut(), overrides.as_object()) {
        for (k, v) in src {
            dst.insert(k.clone(), v.clone());
        }
    }
    base
}

#[test]
fn parses_valid_index_including_es_and_fr_descriptions() {
    let catalog = parse_index(
        &index(
            vec![
                entry(json!({
                    "description": {
                        "en": "Deep blue",
                        "ru": "Глубокий синий",
                        "es": "Azul profundo",
                        "fr": "Bleu profond"
                    }
                })),
                entry(json!({ "id": "carbon", "font": null, "scheme": "white" })),
            ],
            json!({}),
        ),
        "8.5.2",
    )
    .unwrap();
    let ids: Vec<_> = catalog.themes.iter().map(|t| t.id.as_str()).collect();
    assert_eq!(ids, vec!["midnight", "carbon"]);
    assert_eq!(catalog.rev, rev('f'));
    assert_eq!(catalog.revoked.len(), 1);
    assert_eq!(catalog.revoked[0].id, "old-theme");
    assert_eq!(catalog.revoked[0].hash, sha('9'));

    let midnight = &catalog.themes[0];
    let carbon = &catalog.themes[1];
    assert!(midnight.compatible);
    assert_eq!(midnight.font.as_deref(), Some("onest"));
    assert_eq!(carbon.font, None);
    assert_eq!(midnight.scheme, None);
    assert_eq!(carbon.scheme, Some(ThemeScheme::White));
    assert_eq!(midnight.assets[0].path, "assets/stars.svg");
    assert_eq!(
        pick_description(&midnight.description, "es"),
        "Azul profundo"
    );
    assert_eq!(
        pick_description(&midnight.description, "fr"),
        "Bleu profond"
    );
}

#[test]
fn rejects_unknown_schema_and_bad_top_rev() {
    assert!(
        parse_index(
            &index(vec![entry(json!({}))], json!({ "schema": 2 })),
            "8.5.2"
        )
        .is_none()
    );
    assert!(parse_index(&Value::Null, "8.5.2").is_none());
    assert!(parse_index(&json!([]), "8.5.2").is_none());
    assert!(
        parse_index(
            &index(vec![entry(json!({}))], json!({ "rev": "main" })),
            "8.5.2"
        )
        .is_none()
    );
    assert!(
        parse_index(
            &index(vec![entry(json!({}))], json!({ "rev": rev('F') })),
            "8.5.2"
        )
        .is_none()
    );
}

#[test]
fn skips_bad_and_revoked_entries() {
    let bad = vec![
        entry(json!({ "id": "bad-rev", "rev": "refs/heads/main" })),
        entry(json!({ "id": "Bad_Id" })),
        entry(json!({ "id": "tools" })),
        entry(
            json!({ "id": "dots", "css": { "path": "../theme.css", "sha256": sha('d'), "size": 9120 } }),
        ),
        entry(
            json!({ "id": "dotdot-asset", "assets": [{ "path": "assets/../x.svg", "sha256": sha('e'), "size": 9222 }] }),
        ),
        entry(json!({ "id": "bad-sha", "hash": "abc" })),
        entry(
            json!({ "id": "big-asset", "size": 9120 + 2_000_000, "assets": [{ "path": "assets/stars.svg", "sha256": sha('e'), "size": 2_000_000 }] }),
        ),
        entry(json!({ "id": "bad-color", "accent": "#FFF" })),
        entry(json!({ "id": "bad-font", "font": "comic-sans" })),
        entry(json!({ "id": "bad-scheme", "scheme": "light" })),
        entry(json!({ "id": "bidi-name", "name": "Mid\u{202e}night" })),
        entry(json!({ "id": "bad-size", "size": 1 })),
        entry(json!({ "id": "old-theme", "hash": sha('9') })),
        entry(json!({})),
    ];
    let catalog = parse_index(&index(bad, json!({})), "8.5.2").unwrap();
    let ids: Vec<_> = catalog.themes.iter().map(|t| t.id.as_str()).collect();
    assert_eq!(ids, vec!["midnight"]);
}

#[test]
fn min_app_compares_numerically_and_urls_use_entry_rev() {
    let catalog = parse_index(
        &index(
            vec![
                entry(json!({ "minApp": "8.6.0" })),
                entry(json!({ "id": "future", "minApp": "8.11.0" })),
            ],
            json!({}),
        ),
        "8.10.0",
    )
    .unwrap();
    let compat: Vec<_> = catalog.themes.iter().map(|t| t.compatible).collect();
    assert_eq!(compat, vec![true, false]);

    let old = parse_index(
        &index(vec![entry(json!({ "minApp": "8.6.0" }))], json!({})),
        "8.5.2",
    )
    .unwrap();
    assert!(!old.themes[0].compatible);

    let theme = &old.themes[0];
    assert_eq!(
        file_url(RAW, &theme.rev, &theme.id, &theme.css.path),
        format!("{RAW}/{}/themes/midnight/theme.css", rev('a'))
    );
    assert_eq!(
        index_url(RAW),
        format!("{RAW}/refs/heads/themes-dist/v1/index.json")
    );
    assert_eq!(local_name(&theme.assets[0]), format!("{}.svg", sha('e')));
}

#[test]
fn description_falls_back_en_then_ru_then_any() {
    let both = BTreeMap::from([
        ("ru".to_owned(), "Синий".to_owned()),
        ("en".to_owned(), "Blue".to_owned()),
    ]);
    assert_eq!(pick_description(&both, "ru"), "Синий");
    assert_eq!(pick_description(&both, "ko"), "Blue");

    let ru_tr = BTreeMap::from([
        ("ru".to_owned(), "Синий".to_owned()),
        ("tr".to_owned(), "Mavi".to_owned()),
    ]);
    assert_eq!(pick_description(&ru_tr, "ko"), "Синий");

    let only_tr = BTreeMap::from([("tr".to_owned(), "Mavi".to_owned())]);
    assert_eq!(pick_description(&only_tr, "en"), "Mavi");
}

#[test]
fn parses_mini_player_fields_and_preserves_9_1_0_size_contract() {
    let mp = json!({ "path": "mini-player.json", "sha256": sha('1'), "size": 2400 });
    let prev = json!({
        "path": "mini-preview.png",
        "sha256": sha('2'),
        "size": 12000,
        "width": 736,
        "height": 500
    });
    let prev_game = json!({
        "path": "mini-preview-game.png",
        "sha256": sha('3'),
        "size": 9000,
        "width": 664,
        "height": 232
    });
    let raw = index(
        vec![entry(json!({
            "miniPlayer": mp,
            "miniPreview": prev,
            "miniPreviewGame": prev_game,
            "size": 9120 + 9222
        }))],
        json!({}),
    );
    let catalog = parse_index(&raw, "9.2.0").unwrap();
    assert_eq!(catalog.themes.len(), 1);
    let theme = &catalog.themes[0];
    assert_eq!(theme.size, 9120 + 9222);
    assert_eq!(
        theme
            .mini_player
            .as_ref()
            .map(|f| (f.path.as_str(), f.size)),
        Some(("mini-player.json", 2400))
    );
    assert_eq!(
        theme
            .mini_preview
            .as_ref()
            .map(|p| (p.path.as_str(), p.width, p.height)),
        Some(("mini-preview.png", 736, 500))
    );
    assert_eq!(
        theme
            .mini_preview_game
            .as_ref()
            .map(|p| (p.path.as_str(), p.width, p.height)),
        Some(("mini-preview-game.png", 664, 232))
    );

    let wrong_size = index(
        vec![entry(json!({
            "miniPlayer": mp,
            "size": 9120 + 9222 + 2400
        }))],
        json!({}),
    );
    assert!(parse_index(&wrong_size, "9.1.0").unwrap().themes.is_empty());
}
