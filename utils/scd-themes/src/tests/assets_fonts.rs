use std::sync::Arc;

use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use sc_app::PickText;
use scd_settings::{InterfaceFont, Scheme};

use crate::custom_assets::assets_dir;
use crate::fonts::fonts_dir;
use crate::look::{CoverPalette, ResolvedScheme, WHITE_BG, fit_accent};
use crate::slices::ThemeNoticeKind;
use crate::tests::harness::{FakePicker, TestEnv};

const PNG_1X1: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==";

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn css_assets_and_fonts_pick_and_remove_with_fake_picker() {
    let src_dir = tempfile::tempdir().unwrap();
    let png_path = src_dir.path().join("My BG!.PNG");
    std::fs::write(&png_path, BASE64.decode(PNG_1X1).unwrap()).unwrap();
    let bad_path = src_dir.path().join("fake.png");
    std::fs::write(&bad_path, b"not a png").unwrap();
    let font_path = src_dir.path().join("Cool_Font;\"Name.woff2");
    std::fs::write(&font_path, b"wOF2\x00\x01\x00\x00testfontdata").unwrap();

    let picker = Arc::new(FakePicker::new(vec![png_path.clone()]));
    let env = TestEnv::build(
        "http://127.0.0.1:1",
        Some(picker.clone()),
        Vec::new(),
        |_| {},
    );

    let first = env
        .themes
        .pick_css_asset(PickText::default())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(first.name, "my-bg.png");
    assert_eq!(first.url, "/m/css_assets/my-bg.png");
    assert_eq!(first.snippet, "url(\"sc-assets/my-bg.png\")");
    assert!(assets_dir(env.dir.path()).join("my-bg.png").exists());

    let second = env
        .themes
        .pick_css_asset(PickText::default())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(second.name, "my-bg-2.png");
    assert_eq!(env.themes.css_assets().items.len(), 2);

    picker.set(vec![bad_path]);
    assert!(
        env.themes
            .pick_css_asset(PickText::default())
            .await
            .is_err()
    );
    assert_eq!(
        env.themes.error().last.unwrap().kind,
        ThemeNoticeKind::CssAssetType
    );

    env.themes.remove_css_asset("my-bg.png").unwrap();
    assert!(!assets_dir(env.dir.path()).join("my-bg.png").exists());
    assert_eq!(env.themes.css_assets().items.len(), 1);
    assert!(env.themes.remove_css_asset("../escape.png").is_err());

    picker.set(vec![font_path]);
    let picked_font = env
        .themes
        .pick_font(PickText::default())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(picked_font.font, InterfaceFont::Custom);
    assert_eq!(picked_font.custom_name, "Cool FontName");
    assert_eq!(picked_font.custom_file, "Cool-FontName.woff2");
    assert_eq!(
        picked_font.custom_url.as_deref(),
        Some("/m/fonts/Cool-FontName.woff2")
    );
    assert!(
        fonts_dir(env.dir.path())
            .join("Cool-FontName.woff2")
            .exists()
    );
    assert!(env.themes.look().vars["--font-sans"].starts_with("\"Cool FontName\","));

    let after_remove = env.themes.remove_font();
    assert_eq!(after_remove.font, InterfaceFont::Inter);
    assert!(after_remove.custom_name.is_empty());
    assert!(after_remove.custom_file.is_empty());
    assert_eq!(after_remove.custom_url, None);
    assert!(
        !fonts_dir(env.dir.path())
            .join("Cool-FontName.woff2")
            .exists()
    );
    assert_eq!(env.desktop.get().interface_font, InterfaceFont::Inter);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn look_variables_cover_palette_safe_mode_and_panic_toggle() {
    assert_eq!(fit_accent("#ffffff", ResolvedScheme::White), "#16141c");
    assert_eq!(fit_accent("#ffffff", ResolvedScheme::Dark), "#ffffff");
    assert_eq!(fit_accent("#c0256a", ResolvedScheme::White), "#c0256a");

    let env = TestEnv::build("http://127.0.0.1:1", None, Vec::new(), |_| {});
    let _ = env
        .app
        .dispatch(
            "settings.desktop_patch",
            serde_json::json!({
                "scheme": "system",
                "coverAccent": true,
                "customCss": "@import 'https://evil.test/x.css'; a{background:url(sc-assets/bg.png)}",
                "customCssEnabled": true
            }),
        )
        .await
        .unwrap();

    env.wait_for(|| env.themes.custom_css().blocked_count == 1)
        .await;
    let custom = env.themes.custom_css();
    assert!(custom.enabled);
    assert!(!custom.suppressed);
    assert_eq!(custom.blocked_count, 1);
    assert!(custom.css.contains("url(\"/m/css_assets/bg.png\")"));
    assert!(!custom.css.contains("evil.test"));

    env.themes.set_system_scheme(ResolvedScheme::White);
    env.themes.set_cover_palette(Some(CoverPalette {
        accent: Some("#112233".to_owned()),
        tint: None,
    }));
    let look = env.themes.look();
    assert_eq!(look.scheme, ResolvedScheme::White);
    assert_eq!(look.bg, WHITE_BG);
    assert_eq!(look.accent, "#112233");
    assert_eq!(look.vars["--color-accent"], "#112233");
    assert_eq!(look.vars["--bg-primary"], WHITE_BG);
    assert_eq!(look.vars["--color-accent-contrast"], "#ffffff");

    let off = env.themes.panic_toggle();
    assert!(off.safe_mode);
    assert!(off.changed);
    assert!(env.themes.custom_css().suppressed);
    assert!(env.themes.custom_css().css.is_empty());

    let back = env.themes.panic_toggle();
    assert!(!back.safe_mode);
    assert!(back.changed);
    assert!(!env.themes.custom_css().suppressed);
    assert!(!env.themes.custom_css().css.is_empty());

    let safe_boot = TestEnv::build(
        "http://127.0.0.1:1",
        None,
        vec!["app".to_owned(), "--no-custom-css".to_owned()],
        |_| {},
    );
    assert!(safe_boot.themes.custom_css().suppressed);
    assert!(!safe_boot.desktop.get().custom_css_enabled);
    assert_eq!(safe_boot.desktop.get().scheme, Scheme::Dark);
}
