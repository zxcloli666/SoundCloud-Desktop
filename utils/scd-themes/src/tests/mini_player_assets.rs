use serde_json::{Value, json};

use crate::mini_player::{
    MINI_PLAYER_MAX_ANIM_DURATION_MS, MINI_PLAYER_MAX_ANIMATIONS, MINI_PLAYER_MAX_ASSET_BYTES,
    MINI_PLAYER_MAX_ASSETS, MINI_PLAYER_MAX_ASSETS_TOTAL_BYTES, MINI_PLAYER_MAX_IMAGE_SIDE,
    MINI_PLAYER_MAX_KEYFRAMES, MINI_PLAYER_MIN_ANIM_DURATION_MS, MINI_PREVIEW_MAX_BYTES,
    MINI_PREVIEW_MAX_SIDE, MINI_PREVIEW_MIN_SIDE, validate_mini_player_bundle_dir,
    validate_mini_player_bytes, validate_mini_preview_bytes,
};
use crate::tests::mini_player_limits::check_err;

pub(crate) fn png_header(width: u32, height: u32, pad_bytes: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(33 + pad_bytes);
    out.extend_from_slice(&[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]);
    out.extend_from_slice(&13u32.to_be_bytes());
    out.extend_from_slice(b"IHDR");
    out.extend_from_slice(&width.to_be_bytes());
    out.extend_from_slice(&height.to_be_bytes());
    out.extend_from_slice(&[8, 6, 0, 0, 0, 0, 0, 0, 0]);
    out.resize(out.len() + pad_bytes, 0);
    out
}

#[test]
fn rejects_animation_limits() {
    let one_anim = json!({
        "property": "opacity",
        "durationMs": 1000,
        "keyframes": [
            { "at": 0.0, "value": 0.4 },
            { "at": 1.0, "value": 1.0 }
        ]
    });
    let too_many: Vec<Value> = (0..=MINI_PLAYER_MAX_ANIMATIONS)
        .map(|i| {
            json!({
                "id": format!("a{i}"),
                "type": "rect",
                "rect": [0, 0, 8, 8],
                "fill": "#ffffff",
                "animations": [one_anim]
            })
        })
        .collect();
    check_err(
        &json!({ "version": 1, "decorUnder": too_many }),
        &format!("exceeds limit {MINI_PLAYER_MAX_ANIMATIONS}"),
    );

    let too_many_kf: Vec<Value> = (0..=MINI_PLAYER_MAX_KEYFRAMES)
        .map(|i| json!({ "at": i as f32 / MINI_PLAYER_MAX_KEYFRAMES as f32, "value": 0.5 }))
        .collect();
    check_err(
        &json!({
            "version": 1,
            "decorUnder": [{
                "id": "k",
                "type": "rect",
                "rect": [0, 0, 8, 8],
                "fill": "#ffffff",
                "animations": [{ "property": "opacity", "durationMs": 1000, "keyframes": too_many_kf }]
            }]
        }),
        &format!("2..={MINI_PLAYER_MAX_KEYFRAMES}"),
    );

    check_err(
        &json!({
            "version": 1,
            "decorUnder": [{
                "id": "fast",
                "type": "rect",
                "rect": [0, 0, 8, 8],
                "fill": "#ffffff",
                "animations": [{
                    "property": "opacity",
                    "durationMs": MINI_PLAYER_MIN_ANIM_DURATION_MS - 1,
                    "keyframes": [{ "at": 0.0, "value": 0.0 }, { "at": 1.0, "value": 1.0 }]
                }]
            }]
        }),
        "durationMs",
    );

    check_err(
        &json!({
            "version": 1,
            "decorUnder": [{
                "id": "slow",
                "type": "rect",
                "rect": [0, 0, 8, 8],
                "fill": "#ffffff",
                "animations": [{
                    "property": "opacity",
                    "durationMs": MINI_PLAYER_MAX_ANIM_DURATION_MS + 1,
                    "keyframes": [{ "at": 0.0, "value": 0.0 }, { "at": 1.0, "value": 1.0 }]
                }]
            }]
        }),
        "durationMs",
    );
}

#[test]
fn rejects_asset_count_size_total_and_dimensions() {
    let small_png = png_header(32, 32, 0);
    let too_many_layers: Vec<Value> = (0..=MINI_PLAYER_MAX_ASSETS)
        .map(|i| {
            json!({
                "id": format!("img{i}"),
                "type": "image",
                "rect": [0, 0, 16, 16],
                "asset": format!("a{i}.png")
            })
        })
        .collect();
    let raw = serde_json::to_vec(&json!({ "version": 1, "decorUnder": too_many_layers })).unwrap();
    let (parsed, report) = validate_mini_player_bytes(&raw, |_| Some(small_png.clone()));
    assert!(parsed.is_none());
    assert!(
        report
            .errors
            .iter()
            .any(|e| e.contains(&format!("limit is {MINI_PLAYER_MAX_ASSETS}"))),
        "{:?}",
        report.errors
    );

    let one_img = serde_json::to_vec(&json!({
        "version": 1,
        "decorUnder": [{ "id": "i", "type": "image", "rect": [0, 0, 16, 16], "asset": "big.png" }]
    }))
    .unwrap();
    let oversized_bytes = png_header(32, 32, MINI_PLAYER_MAX_ASSET_BYTES);
    let (_, report) = validate_mini_player_bytes(&one_img, |_| Some(oversized_bytes.clone()));
    assert!(
        report
            .errors
            .iter()
            .any(|e| e.contains(&MINI_PLAYER_MAX_ASSET_BYTES.to_string())),
        "{:?}",
        report.errors
    );

    let wide_png = png_header(MINI_PLAYER_MAX_IMAGE_SIDE + 1, 64, 0);
    let (_, report) = validate_mini_player_bytes(&one_img, |_| Some(wide_png.clone()));
    assert!(
        report
            .errors
            .iter()
            .any(|e| e.contains(&format!("{MINI_PLAYER_MAX_IMAGE_SIDE} px"))),
        "{:?}",
        report.errors
    );

    let five_layers: Vec<Value> = (0..5)
        .map(|i| {
            json!({
                "id": format!("b{i}"),
                "type": "image",
                "rect": [0, 0, 16, 16],
                "asset": format!("b{i}.png")
            })
        })
        .collect();
    let five_raw = serde_json::to_vec(&json!({ "version": 1, "decorUnder": five_layers })).unwrap();
    let chunk_png = png_header(32, 32, MINI_PLAYER_MAX_ASSET_BYTES - 1024);
    let (_, report) = validate_mini_player_bytes(&five_raw, |_| Some(chunk_png.clone()));
    assert!(
        report
            .errors
            .iter()
            .any(|e| e.contains(&MINI_PLAYER_MAX_ASSETS_TOTAL_BYTES.to_string())),
        "{:?}",
        report.errors
    );
}

#[test]
fn validates_mini_previews_in_rust() {
    let ok_png = png_header(736, 500, 0);
    let meta = validate_mini_preview_bytes("mini-preview.png", &ok_png).unwrap();
    assert_eq!(meta.path, "mini-preview.png");
    assert_eq!(meta.width, 736);
    assert_eq!(meta.height, 500);
    assert_eq!(meta.size as usize, ok_png.len());
    assert_eq!(meta.sha256.len(), 64);

    let err_fake = validate_mini_preview_bytes("mini-preview.png", b"not png").unwrap_err();
    assert!(err_fake.contains("content is not png"), "{err_fake}");

    let big_png = png_header(736, 500, MINI_PREVIEW_MAX_BYTES);
    let err_big = validate_mini_preview_bytes("mini-preview.png", &big_png).unwrap_err();
    assert!(
        err_big.contains(&MINI_PREVIEW_MAX_BYTES.to_string()),
        "{err_big}"
    );

    let tiny_png = png_header(MINI_PREVIEW_MIN_SIDE - 1, 200, 0);
    let err_tiny = validate_mini_preview_bytes("mini-preview-game.png", &tiny_png).unwrap_err();
    assert!(err_tiny.contains("outside"), "{err_tiny}");

    let huge_png = png_header(MINI_PREVIEW_MAX_SIDE + 1, 500, 0);
    let err_huge = validate_mini_preview_bytes("mini-preview-game.png", &huge_png).unwrap_err();
    assert!(err_huge.contains("outside"), "{err_huge}");

    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("mini-player.json"),
        serde_json::to_vec(&json!({ "version": 1 })).unwrap(),
    )
    .unwrap();
    std::fs::write(dir.path().join("mini-preview.png"), &ok_png).unwrap();
    std::fs::write(dir.path().join("mini-preview-game.png"), b"bad").unwrap();
    let report = validate_mini_player_bundle_dir(dir.path());
    assert!(report.mini_player.is_some());
    assert!(report.mini_preview.is_some());
    assert!(report.mini_preview_game.is_none());
    assert!(
        report
            .errors
            .iter()
            .any(|e| e.contains("mini-preview-game.png: content is not png")),
        "{:?}",
        report.errors
    );
}
