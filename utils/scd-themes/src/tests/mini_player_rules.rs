use std::fs;

use serde_json::{Value, json};

use crate::mini_player::{
    ActiveMiniPlayerSlice, MINI_PLAYER_KEY, REQUIRED_SLOTS, validate_mini_player_bytes,
};
use crate::slices::{ERROR_KEY, LOOK_KEY, ThemeErrorSlice, ThemeNoticeKind};
use crate::tests::harness::{CatalogServer, TestEnv};
use crate::tests::mini_player_assets::png_header;

fn read_slice<T: serde::de::DeserializeOwned>(env: &TestEnv, key: &str) -> T {
    let val = env.app.store().get(key).expect(key).value;
    serde_json::from_value((*val).clone()).unwrap()
}

fn check_err(val: &Value, expected_substr: &str) {
    let raw = serde_json::to_vec(val).unwrap();
    let (parsed, report) = validate_mini_player_bytes(&raw, |_| None);
    assert!(parsed.is_none(), "expected error '{expected_substr}'");
    assert!(
        report.errors.iter().any(|e| e.contains(expected_substr)),
        "expected '{expected_substr}', got {:?}",
        report.errors
    );
}

#[test]
fn required_slots_cannot_be_missing_hidden_offwindow_tiny_or_covered() {
    let mut explicit_slots = serde_json::Map::new();
    for &name in REQUIRED_SLOTS {
        if name != "play" {
            explicit_slots.insert(name.to_owned(), json!({}));
        }
    }
    check_err(
        &json!({ "version": 1, "slotsMode": "explicit", "slots": explicit_slots }),
        "missing required slot 'play'",
    );

    for &req in REQUIRED_SLOTS {
        check_err(
            &json!({ "version": 1, "slots": { req: { "visible": false } } }),
            &format!("required slot '{req}' cannot be hidden"),
        );
    }

    check_err(
        &json!({ "version": 1, "slots": { "close": { "rect": [360, 10, 22, 20] } } }),
        "required slot 'close' is outside the window",
    );

    check_err(
        &json!({ "version": 1, "slots": { "play": { "size": [6, 6] } } }),
        "required slot 'play' size 6x6 is smaller",
    );

    check_err(
        &json!({
            "version": 1,
            "decorOver": [{
                "id": "blocker",
                "type": "rect",
                "rect": [76, 155, 52, 44],
                "fill": "#00000088",
                "interactive": true
            }]
        }),
        "required slot 'play' is covered by interactive layer 'blocker'",
    );

    check_err(
        &json!({
            "version": 1,
            "slots": {
                "like": { "rect": [80, 159, 44, 36] }
            }
        }),
        "required slot 'play' hit area is covered by 'like'",
    );
}

#[test]
fn optional_slots_can_be_hidden() {
    let raw = serde_json::to_vec(&json!({
        "version": 1,
        "slots": {
            "up-next": { "visible": false },
            "vu-meter": { "visible": false },
            "dislike": { "visible": false },
            "add-playlist": { "visible": false }
        }
    }))
    .unwrap();
    let (parsed, report) = validate_mini_player_bytes(&raw, |_| None);
    assert!(parsed.is_some(), "{:?}", report.errors);
    assert!(report.errors.is_empty());
}

#[test]
fn rejects_svg_with_script_and_fake_png() {
    let svg_theme = serde_json::to_vec(&json!({
        "version": 1,
        "decorOver": [{
            "id": "badsvg",
            "type": "svg",
            "rect": [0, 0, 24, 24],
            "asset": "evil.svg"
        }]
    }))
    .unwrap();
    let evil_svg = b"<svg xmlns=\"http://www.w3.org/2000/svg\"><script>alert(1)</script></svg>";
    let (parsed, report) = validate_mini_player_bytes(&svg_theme, |_| Some(evil_svg.to_vec()));
    assert!(parsed.is_none());
    assert!(
        report.errors.iter().any(|e| e.contains("script")),
        "{:?}",
        report.errors
    );

    let png_theme = serde_json::to_vec(&json!({
        "version": 1,
        "decorUnder": [{
            "id": "badpng",
            "type": "image",
            "rect": [0, 0, 24, 24],
            "asset": "fake.png"
        }]
    }))
    .unwrap();
    let fake_png = b"not a png file at all";
    let (parsed, report) = validate_mini_player_bytes(&png_theme, |_| Some(fake_png.to_vec()));
    assert!(parsed.is_none());
    assert!(
        report
            .errors
            .iter()
            .any(|e| e.contains("content does not match .png")),
        "{:?}",
        report.errors
    );

    let jpeg_as_png = [0xffu8, 0xd8, 0xff, 0xe0, 0x00, 0x10, b'J', b'F', b'I', b'F'];
    let (parsed, report) = validate_mini_player_bytes(&png_theme, |_| Some(jpeg_as_png.to_vec()));
    assert!(parsed.is_none());
    assert!(
        report
            .errors
            .iter()
            .any(|e| e.contains("content does not match .png")),
        "{:?}",
        report.errors
    );

    let valid_png = png_header(32, 32, 0);
    let (parsed, report) = validate_mini_player_bytes(&png_theme, |_| Some(valid_png.clone()));
    assert!(parsed.is_some(), "{:?}", report.errors);
}

#[tokio::test]
async fn dev_theme_loads_falls_back_with_reason_and_live_reloads() {
    let dev = tempfile::tempdir().unwrap();
    let dir = dev.path();
    fs::write(
        dir.join("theme.json"),
        serde_json::to_vec(&json!({
            "id": "dev-live",
            "name": "Dev Live",
            "version": "1.0.0",
            "author": { "name": "Tester" },
            "description": { "en": "Test" },
            "license": "MIT",
            "accent": "#ff44aa",
            "background": "#120c18",
            "scheme": "dark",
            "font": "inter"
        }))
        .unwrap(),
    )
    .unwrap();
    fs::write(dir.join("theme.css"), ":root { --demo: 1; }\n").unwrap();
    fs::write(
        dir.join("mini-player.json"),
        serde_json::to_vec(&json!({
            "version": 1,
            "window": { "material": "none", "fill": "#120c18" }
        }))
        .unwrap(),
    )
    .unwrap();

    let server = CatalogServer::start().await;
    let env = TestEnv::build_with_dev_dir(&server.base, dir.to_path_buf());

    let slice: ActiveMiniPlayerSlice = read_slice(&env, MINI_PLAYER_KEY);
    assert!(slice.active);
    assert!(slice.error.is_none());
    let rev1 = slice.revision;
    assert!(env.themes.active_mini_player().is_some());

    fs::write(
        dir.join("mini-player.json"),
        serde_json::to_vec(&json!({
            "version": 1,
            "slots": { "play": { "visible": false } }
        }))
        .unwrap(),
    )
    .unwrap();

    env.wait_for(|| {
        let s: ActiveMiniPlayerSlice = read_slice(&env, MINI_PLAYER_KEY);
        s.revision > rev1 && !s.active
    })
    .await;

    let slice_bad: ActiveMiniPlayerSlice = read_slice(&env, MINI_PLAYER_KEY);
    assert!(!slice_bad.active);
    assert!(
        slice_bad
            .error
            .as_deref()
            .is_some_and(|e| e.contains("required slot 'play' cannot be hidden")),
        "{:?}",
        slice_bad.error
    );
    assert!(env.themes.active_mini_player().is_none());

    let err_slice: ThemeErrorSlice = read_slice(&env, ERROR_KEY);
    let notice = err_slice.last.expect("fallback error notice");
    assert_eq!(notice.kind, ThemeNoticeKind::MiniPlayerFallback);
    assert!(
        notice
            .message
            .contains("required slot 'play' cannot be hidden")
    );

    let look: serde_json::Value = read_slice(&env, LOOK_KEY);
    assert_eq!(look["accent"], "#ff44aa");
    assert_eq!(look["bg"], "#120c18");

    let rev_bad = slice_bad.revision;
    fs::write(
        dir.join("mini-player.json"),
        serde_json::to_vec(&json!({
            "version": 1,
            "window": { "material": "acrylic", "fill": "#120c18cc" }
        }))
        .unwrap(),
    )
    .unwrap();

    env.wait_for(|| {
        let s: ActiveMiniPlayerSlice = read_slice(&env, MINI_PLAYER_KEY);
        s.revision > rev_bad && s.active
    })
    .await;

    let slice_ok: ActiveMiniPlayerSlice = read_slice(&env, MINI_PLAYER_KEY);
    assert!(slice_ok.active);
    assert!(slice_ok.error.is_none());
    assert!(env.themes.active_mini_player().is_some());

    let err_after: ThemeErrorSlice = read_slice(&env, ERROR_KEY);
    assert!(err_after.last.is_none());
}
