use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::mini_player::{
    MINI_PLAYER_MAX_BLEED, MINI_PLAYER_MAX_BLUR, MINI_PLAYER_MAX_BYTES,
    MINI_PLAYER_MAX_DEFINED_LAYERS, MINI_PLAYER_MAX_GLOWS, MINI_PLAYER_MAX_GROUP_DEPTH,
    MINI_PLAYER_MAX_HEIGHT, MINI_PLAYER_MAX_LAYERS, MINI_PLAYER_MAX_PALETTE_ENTRIES,
    MINI_PLAYER_MAX_PATH_COMMANDS, MINI_PLAYER_MAX_SHADOW_BLUR, MINI_PLAYER_MAX_SHADOWS,
    MINI_PLAYER_MAX_TEXT_CHARS, MINI_PLAYER_MAX_WIDTH, MINI_PLAYER_MIN_HEIGHT,
    MINI_PLAYER_MIN_WIDTH, mini_player_schema_string, validate_mini_player_bytes,
    validate_mini_player_dir,
};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}

pub(crate) fn check_err(val: &Value, expected_substr: &str) {
    let raw = serde_json::to_vec(val).unwrap();
    let (parsed, report) = validate_mini_player_bytes(&raw, |_| None);
    assert!(
        parsed.is_none(),
        "expected error containing '{expected_substr}'"
    );
    assert!(
        report.errors.iter().any(|e| e.contains(expected_substr)),
        "expected '{expected_substr}', got {:?}",
        report.errors
    );
}

#[test]
fn schema_file_matches_rust_generator() {
    let on_disk = std::fs::read_to_string(repo_root().join("themes/mini-player.schema.json"))
        .expect("read themes/mini-player.schema.json")
        .replace("\r\n", "\n");
    assert_eq!(on_disk, mini_player_schema_string());
}

#[test]
fn all_builtin_mini_player_themes_validate_cleanly() {
    let themes_dir = repo_root().join("themes");
    for id in [
        "bonbon",
        "carbon",
        "midnight",
        "night-flight",
        "sugar-cloud",
    ] {
        let dir = themes_dir.join(id);
        let (parsed, report) = validate_mini_player_dir(&dir);
        assert!(parsed.is_some(), "{id} failed: {:?}", report.errors);
        assert!(report.errors.is_empty(), "{id} errors: {:?}", report.errors);
    }
}

#[test]
fn rejects_json_over_byte_limit() {
    let mut raw = b"{\"version\":1,\"window\":{}}".to_vec();
    raw.resize(MINI_PLAYER_MAX_BYTES + 1, b' ');
    let (parsed, report) = validate_mini_player_bytes(&raw, |_| None);
    assert!(parsed.is_none());
    assert!(
        report
            .errors
            .iter()
            .any(|e| e.contains(&MINI_PLAYER_MAX_BYTES.to_string())),
        "{:?}",
        report.errors
    );
}

#[test]
fn rejects_active_and_defined_layer_limits() {
    let mk = |prefix: &str, count: usize| -> Vec<Value> {
        (0..count)
            .map(|i| {
                json!({
                    "id": format!("{prefix}{i}"),
                    "type": "rect",
                    "rect": [0, 0, 10, 10],
                    "fill": "#ffffff"
                })
            })
            .collect()
    };
    check_err(
        &json!({ "version": 1, "decorUnder": mk("l", MINI_PLAYER_MAX_LAYERS + 1) }),
        &format!("exceeds limit {MINI_PLAYER_MAX_LAYERS}"),
    );

    let half = MINI_PLAYER_MAX_LAYERS / 2;
    let remaining = MINI_PLAYER_MAX_DEFINED_LAYERS + 1 - half * 3;
    check_err(
        &json!({
            "version": 1,
            "decorUnder": mk("u", half),
            "states": {
                "game": { "decorUnder": mk("g", half) },
                "gameCompact": { "decorUnder": mk("c", half) },
                "gameFull": { "decorUnder": mk("f", remaining) }
            }
        }),
        &format!("exceeds limit {MINI_PLAYER_MAX_DEFINED_LAYERS}"),
    );
}

#[test]
fn rejects_group_depth_path_shadow_glow_blur_palette_text_limits() {
    let mut nested = json!({
        "id": "leaf",
        "type": "rect",
        "rect": [0, 0, 10, 10],
        "fill": "#ffffff"
    });
    for d in 0..=MINI_PLAYER_MAX_GROUP_DEPTH {
        nested = json!({ "id": format!("g{d}"), "type": "group", "children": [nested] });
    }
    check_err(&json!({ "version": 1, "decorUnder": [nested] }), "depth");

    let mut cmds = vec![json!({ "op": "move", "x": 0, "y": 0 })];
    for i in 0..MINI_PLAYER_MAX_PATH_COMMANDS {
        cmds.push(json!({ "op": "line", "x": i as f32, "y": 10.0 }));
    }
    check_err(
        &json!({
            "version": 1,
            "decorUnder": [{ "id": "p", "type": "path", "commands": cmds, "fill": "#ffffff" }]
        }),
        &format!("1..={MINI_PLAYER_MAX_PATH_COMMANDS}"),
    );

    let shadows: Vec<Value> = (0..=MINI_PLAYER_MAX_SHADOWS)
        .map(|_| json!({ "offsetX": 0, "offsetY": 2, "blur": 4, "color": "#00000044" }))
        .collect();
    check_err(
        &json!({ "version": 1, "window": { "shadows": shadows } }),
        &format!("limit {MINI_PLAYER_MAX_SHADOWS}"),
    );

    let glows: Vec<Value> = (0..=MINI_PLAYER_MAX_GLOWS)
        .map(|_| json!({ "radius": 8, "color": "#ff00ff55" }))
        .collect();
    check_err(
        &json!({ "version": 1, "window": { "glows": glows } }),
        &format!("limit {MINI_PLAYER_MAX_GLOWS}"),
    );

    check_err(
        &json!({
            "version": 1,
            "decorUnder": [{
                "id": "b",
                "type": "rect",
                "rect": [0, 0, 10, 10],
                "fill": "#ffffff",
                "blur": MINI_PLAYER_MAX_BLUR + 1.0
            }]
        }),
        &format!("{MINI_PLAYER_MAX_BLUR}"),
    );

    check_err(
        &json!({
            "version": 1,
            "window": {
                "shadows": [{
                    "offsetX": 0,
                    "offsetY": 2,
                    "blur": MINI_PLAYER_MAX_SHADOW_BLUR + 1.0,
                    "color": "#00000044"
                }]
            }
        }),
        &format!("{MINI_PLAYER_MAX_SHADOW_BLUR}"),
    );

    let mut pal = serde_json::Map::new();
    for i in 0..=MINI_PLAYER_MAX_PALETTE_ENTRIES {
        pal.insert(format!("c{i}"), json!("#112233"));
    }
    check_err(
        &json!({ "version": 1, "palette": pal }),
        &format!("limit is {MINI_PLAYER_MAX_PALETTE_ENTRIES}"),
    );

    check_err(
        &json!({
            "version": 1,
            "decorUnder": [{
                "id": "t",
                "type": "text",
                "rect": [0, 0, 100, 20],
                "text": "a".repeat(MINI_PLAYER_MAX_TEXT_CHARS + 1),
                "size": 12,
                "color": "#ffffff"
            }]
        }),
        &format!("{MINI_PLAYER_MAX_TEXT_CHARS}"),
    );
}

#[test]
fn rejects_window_size_and_bleed_limits() {
    check_err(
        &json!({ "version": 1, "window": { "width": MINI_PLAYER_MIN_WIDTH - 1.0 } }),
        "window.width",
    );
    check_err(
        &json!({ "version": 1, "window": { "width": MINI_PLAYER_MAX_WIDTH + 1.0 } }),
        "window.width",
    );
    check_err(
        &json!({ "version": 1, "window": { "height": MINI_PLAYER_MIN_HEIGHT - 1.0 } }),
        "window.height",
    );
    check_err(
        &json!({ "version": 1, "window": { "height": MINI_PLAYER_MAX_HEIGHT + 1.0 } }),
        "window.height",
    );
    check_err(
        &json!({ "version": 1, "window": { "bleed": MINI_PLAYER_MAX_BLEED + 1.0 } }),
        "window.bleed",
    );
}
