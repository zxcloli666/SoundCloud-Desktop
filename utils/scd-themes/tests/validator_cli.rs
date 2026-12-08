use std::io::Write;
use std::process::{Command, Stdio};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde_json::{Value, json};

fn call(payload: Value) -> Value {
    let mut child = Command::new(env!("CARGO_BIN_EXE_scd-themes-validate"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn scd-themes-validate");
    child
        .stdin
        .take()
        .unwrap()
        .write_all(payload.to_string().as_bytes())
        .unwrap();
    let out = child.wait_with_output().expect("wait scd-themes-validate");
    assert!(
        out.status.success(),
        "validator failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    serde_json::from_slice(&out.stdout).expect("validator json stdout")
}

#[test]
fn rules_and_binary_sniffing_work_over_cli() {
    let rules = call(json!({ "op": "rules" }));
    assert_eq!(rules["limits"]["previewMinWidth"], 960);
    assert_eq!(rules["limits"]["previewMinAspect"], 1.4);
    assert_eq!(rules["textLimits"]["name"], 32);

    assert_eq!(
        call(json!({ "op": "check_rule", "kind": "theme_id", "value": "midnight" })),
        json!(true)
    );
    assert_eq!(
        call(json!({ "op": "check_rule", "kind": "theme_id", "value": "tools" })),
        json!(false)
    );
    assert_eq!(
        call(json!({ "op": "compare_versions", "a": "8.10.0", "b": "8.6.0" })),
        json!(1)
    );

    let png_b64 = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==";
    assert_eq!(
        call(json!({ "op": "sniff_asset_type", "bytes": png_b64 })),
        json!("png")
    );
    assert_eq!(
        call(json!({ "op": "image_size", "bytes": png_b64 })),
        json!({ "width": 1, "height": 1 })
    );
    assert_eq!(
        call(json!({ "op": "sniff_asset_type", "bytes": STANDARD.encode(b"wOF2\0\x01\0\0") })),
        json!("woff2")
    );
}

#[test]
fn css_guard_tokens_svg_and_custom_assets_work_over_cli() {
    let inspected = call(json!({
        "op": "inspect_theme_css",
        "css": "a{background:url(https://x.test/a.png);-webkit-app-region:drag}",
        "assets": []
    }));
    let codes: Vec<&str> = inspected["errors"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["code"].as_str().unwrap())
        .collect();
    assert!(codes.contains(&"url"));
    assert!(codes.contains(&"property"));

    let stripped = call(json!({
        "op": "strip_remote_css",
        "css": "@import \"https://x.test/a.css\";a{b:url(https://x.test/a.png)}"
    }));
    assert_eq!(stripped["blocked"], 2);
    assert_eq!(stripped["css"], "/**/a{b:none}");

    let rewritten = call(json!({
        "op": "rewrite_theme_asset_urls",
        "css": "a{background:url(assets/a.webp)}",
        "map": { "a.webp": "http://127.0.0.1:9/a.webp" }
    }));
    assert_eq!(
        rewritten,
        json!("a{background:url(\"http://127.0.0.1:9/a.webp\")}")
    );

    let tokens = call(json!({ "op": "tokenize", "css": "a{b:url(x.png)}" }));
    assert!(
        tokens["tokens"]
            .as_array()
            .unwrap()
            .iter()
            .any(|t| t["type"] == "url")
    );

    let svg = call(json!({ "op": "inspect_svg", "svg": "<svg><script>1</script></svg>" }));
    assert!(!svg["errors"].as_array().unwrap().is_empty());

    let custom = call(json!({
        "op": "resolve_custom_assets",
        "css": "a{background:url(sc-assets/bg.png)}",
        "base": "http://127.0.0.1:4321/css-assets/"
    }));
    assert_eq!(
        custom,
        json!("a{background:url(\"http://127.0.0.1:4321/css-assets/bg.png\")}")
    );
    assert_eq!(
        call(json!({ "op": "is_safe_asset_file", "name": "bg.png" })),
        json!(true)
    );
    assert_eq!(
        call(json!({ "op": "safe_asset_name", "name": "My Photo.PNG" })),
        json!({ "base": "my-photo", "ext": "png" })
    );
}

#[test]
fn catalog_parse_and_helpers_work_over_cli() {
    let sha = "a".repeat(64);
    let rev = "b".repeat(40);
    let catalog = call(json!({
        "op": "parse_index",
        "appVersion": "9.1.0",
        "json": {
            "schema": 1,
            "generated": "2026-10-17T12:00:00Z",
            "rev": rev,
            "themes": [{
                "id": "midnight",
                "rev": rev,
                "name": "Midnight",
                "description": { "en": "Deep blue", "ru": "Синий" },
                "version": "1.0.0",
                "author": { "name": "SoundCloud Desktop", "github": "zxcloli666" },
                "license": "MIT",
                "updated": "2026-10-17T11:58:00Z",
                "hash": sha,
                "size": 100,
                "preview": { "path": "preview.webp", "sha256": sha, "size": 500, "width": 1280, "height": 800 },
                "css": { "path": "theme.css", "sha256": sha, "size": 100 },
                "assets": []
            }],
            "revoked": []
        }
    }));
    assert_eq!(catalog["themes"][0]["id"], "midnight");
    assert_eq!(catalog["themes"][0]["compatible"], true);

    assert_eq!(
        call(json!({
            "op": "file_url",
            "base": "https://raw.example",
            "rev": rev,
            "id": "midnight",
            "path": "theme.css"
        })),
        json!(format!(
            "https://raw.example/{rev}/themes/midnight/theme.css"
        ))
    );
    assert_eq!(
        call(json!({ "op": "index_url", "base": "https://raw.example" })),
        json!("https://raw.example/refs/heads/themes-dist/v1/index.json")
    );
    assert_eq!(
        call(json!({
            "op": "local_name",
            "file": { "path": "assets/stars.svg", "sha256": sha, "size": 10 }
        })),
        json!(format!("{sha}.svg"))
    );
    assert_eq!(
        call(json!({
            "op": "pick_description",
            "description": { "en": "Blue", "ru": "Синий" },
            "lang": "ru"
        })),
        json!("Синий")
    );
}
