use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use sc_net::{Net, NetConfig};
use serde_json::json;

use crate::THEME_FILES_URL_PREFIX;
use crate::catalog::{file_url, index_url};
use crate::seams::NetFetcher;
use crate::tests::harness::{
    CatalogServer, MirrorServer, TestEnv, closed_base, make_theme_entry, sha256_hex,
};

const REV: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const CSS: &[u8] = b"[data-ui=\"app\"]{background:url(assets/stars.svg)}";
const SVG: &[u8] = b"<svg xmlns=\"http://www.w3.org/2000/svg\"><circle r=\"2\"/></svg>";

#[tokio::test]
async fn installs_through_mirror_when_direct_base_is_down() {
    let dead_direct = closed_base();
    let mirror = MirrorServer::start().await;
    let hash = sha256_hex(b"mirror-theme-v1");
    let index = json!({
        "schema": 1,
        "generated": "2026-10-17T12:00:00Z",
        "rev": REV,
        "themes": [make_theme_entry("midnight", REV, "1.0.0", CSS, SVG, &hash)],
        "revoked": []
    });

    let expected_index_url = index_url(&dead_direct);
    let expected_css_url = file_url(&dead_direct, REV, "midnight", "theme.css");
    let expected_svg_url = file_url(&dead_direct, REV, "midnight", "assets/stars.svg");

    mirror.put_target(&expected_index_url, serde_json::to_vec(&index).unwrap());
    mirror.put_target(&expected_css_url, CSS);
    mirror.put_target(&expected_svg_url, SVG);

    let env = TestEnv::build_with_mirror(&dead_direct, &mirror.base, None, Vec::new(), |_| {});
    env.themes.refresh(true).await.unwrap();
    env.themes.install("midnight").await.unwrap();
    env.themes.activate("midnight").await.unwrap();

    let active = env.themes.active();
    assert_eq!(active.id.as_deref(), Some("midnight"));
    assert!(active.css.contains(THEME_FILES_URL_PREFIX));

    let expected_paths = vec![
        format!("/x-target/{}", BASE64.encode(expected_index_url.as_bytes())),
        format!("/x-target/{}", BASE64.encode(expected_css_url.as_bytes())),
        format!("/x-target/{}", BASE64.encode(expected_svg_url.as_bytes())),
    ];
    assert_eq!(mirror.requests(), expected_paths);
    env.themes.shutdown();
}

#[tokio::test]
async fn installs_from_direct_base_when_mirror_is_down() {
    let direct = CatalogServer::start().await;
    let dead_mirror = closed_base();
    let hash = sha256_hex(b"direct-fallback-v1");
    direct.put(&format!("{REV}/themes/midnight/theme.css"), CSS);
    direct.put(&format!("{REV}/themes/midnight/assets/stars.svg"), SVG);
    direct.set_index(&json!({
        "schema": 1,
        "generated": "2026-10-17T12:00:00Z",
        "rev": REV,
        "themes": [make_theme_entry("midnight", REV, "1.0.0", CSS, SVG, &hash)],
        "revoked": []
    }));

    let env = TestEnv::build_with_mirror(&direct.base, &dead_mirror, None, Vec::new(), |_| {});
    env.themes.refresh(true).await.unwrap();
    env.themes.install("midnight").await.unwrap();
    env.themes.activate("midnight").await.unwrap();

    let active = env.themes.active();
    assert_eq!(active.id.as_deref(), Some("midnight"));
    assert!(active.css.contains(THEME_FILES_URL_PREFIX));
    env.themes.shutdown();
}

#[tokio::test]
async fn mirror_url_uses_images_upstream_for_raw_base_only() {
    let dir = tempfile::tempdir().unwrap();
    let mut cfg = NetConfig::new(dir.path(), dir.path().join("cache"));
    cfg.images_upstream = "http://127.0.0.1:9999/".to_owned();
    let net = Net::new(cfg).unwrap();
    let fetcher = NetFetcher::new(net, "http://127.0.0.1:8080/");

    let url = "http://127.0.0.1:8080/refs/heads/themes-dist/v1/index.json";
    assert_eq!(
        fetcher.mirror_url(url),
        Some(format!(
            "http://127.0.0.1:9999/x-target/{}",
            BASE64.encode(url.as_bytes())
        ))
    );
    assert_eq!(fetcher.mirror_url("http://127.0.0.1:80801/other"), None);
    assert_eq!(fetcher.mirror_url("https://example.com/theme.css"), None);
}

#[tokio::test]
async fn a_wrong_file_from_the_mirror_is_fetched_again_directly() {
    let direct = CatalogServer::start().await;
    let mirror = MirrorServer::start().await;
    let hash = sha256_hex(b"mirror-wrong-file-v1");
    let index = json!({
        "schema": 1,
        "generated": "2026-10-17T12:00:00Z",
        "rev": REV,
        "themes": [make_theme_entry("midnight", REV, "1.0.0", CSS, SVG, &hash)],
        "revoked": []
    });
    direct.put(&format!("{REV}/themes/midnight/theme.css"), CSS);
    direct.put(&format!("{REV}/themes/midnight/assets/stars.svg"), SVG);
    direct.set_index(&index);

    let css_url = file_url(&direct.base, REV, "midnight", "theme.css");
    let svg_url = file_url(&direct.base, REV, "midnight", "assets/stars.svg");
    mirror.put_target(
        &index_url(&direct.base),
        serde_json::to_vec(&index).unwrap(),
    );
    mirror.put_target(&css_url, b"[data-ui=\"app\"]{color:red}".to_vec());
    mirror.put_target(&svg_url, SVG);

    let env = TestEnv::build_with_mirror(&direct.base, &mirror.base, None, Vec::new(), |_| {});
    env.themes.refresh(true).await.unwrap();
    env.themes.install("midnight").await.unwrap();
    env.themes.activate("midnight").await.unwrap();

    let active = env.themes.active();
    assert_eq!(active.id.as_deref(), Some("midnight"));
    assert!(active.css.contains("background:url("), "{}", active.css);
    assert!(!active.css.contains("color:red"), "{}", active.css);
    assert!(
        mirror
            .requests()
            .contains(&format!("/x-target/{}", BASE64.encode(css_url.as_bytes())))
    );
    env.themes.shutdown();
}
