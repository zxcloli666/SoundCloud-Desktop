use serde_json::{Map, Value, json};

use crate::mini_player::limits::{
    MINI_PLAYER_MAX_ANIM_DURATION_MS, MINI_PLAYER_MAX_BLUR, MINI_PLAYER_MAX_GLOWS,
    MINI_PLAYER_MAX_KEYFRAMES, MINI_PLAYER_MAX_LAYERS, MINI_PLAYER_MAX_PATH_COMMANDS,
    MINI_PLAYER_MAX_SHADOWS, MINI_PLAYER_MAX_TEXT_CHARS, MINI_PLAYER_MIN_ANIM_DURATION_MS,
    MINI_PLAYER_SLOT_NAMES,
};

pub(crate) fn insert_layer_defs(defs: &mut Map<String, Value>) {
    defs.insert("deckColors".into(), build_deck_colors_def());
    defs.insert("slotStateStyle".into(), build_slot_state_def());
    defs.insert("animation".into(), build_animation_def());
    defs.insert("slotOverride".into(), build_slot_override_def());
    defs.insert("slotsMap".into(), build_slots_map_def());
    defs.insert("decorLayer".into(), build_decor_layer_def());
    defs.insert("sceneStateOverride".into(), build_scene_state_def());
}

fn build_deck_colors_def() -> Value {
    let mut props = Map::new();
    for key in [
        "rim",
        "sheen",
        "bayBg",
        "bayBorder",
        "keyTop",
        "keyBot",
        "keyBorder",
        "keyHover",
        "keyPressed",
        "keyFg",
        "keyShadow",
        "activeBg",
        "activeBorder",
        "activeFg",
        "divider",
        "barIdle",
        "volSegIdle",
        "volSegOn",
        "upnextBg",
        "upnextHover",
        "upnextBorder",
        "gripDot",
        "vuBg",
        "vuBorder",
    ] {
        props.insert(key.into(), json!({ "$ref": "#/$defs/color" }));
    }
    json!({ "type": "object", "additionalProperties": false, "properties": props })
}

fn build_slot_state_def() -> Value {
    json!({
        "type": "object",
        "additionalProperties": false,
        "properties": {
            "opacity": { "type": "number", "minimum": 0, "maximum": 1 },
            "scale": { "type": "number", "minimum": 0.25, "maximum": 2 },
            "translateX": { "type": "number", "minimum": -64, "maximum": 64 },
            "translateY": { "type": "number", "minimum": -64, "maximum": 64 },
            "fill": { "$ref": "#/$defs/paint" },
            "border": { "$ref": "#/$defs/border" },
            "glow": { "$ref": "#/$defs/glow" },
            "fg": { "$ref": "#/$defs/color" }
        }
    })
}

fn build_animation_def() -> Value {
    json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["property", "durationMs", "keyframes"],
        "properties": {
            "property": {
                "enum": [
                    "opacity", "translate-x", "translate-y", "scale-x", "scale-y",
                    "rotate-deg", "blur", "backdrop-blur", "fill-color", "border-width", "glow-radius"
                ]
            },
            "durationMs": { "type": "integer", "minimum": MINI_PLAYER_MIN_ANIM_DURATION_MS, "maximum": MINI_PLAYER_MAX_ANIM_DURATION_MS },
            "delayMs": { "type": "integer", "minimum": 0, "maximum": MINI_PLAYER_MAX_ANIM_DURATION_MS },
            "repeat": { "oneOf": [{ "enum": ["once", "infinite"] }, { "type": "integer", "minimum": 1 }] },
            "alternate": { "type": "boolean" },
            "keyframes": {
                "type": "array",
                "minItems": 2,
                "maxItems": MINI_PLAYER_MAX_KEYFRAMES,
                "items": {
                    "type": "object",
                    "additionalProperties": false,
                    "required": ["at", "value"],
                    "properties": {
                        "at": { "type": "number", "minimum": 0, "maximum": 1 },
                        "value": { "oneOf": [{ "type": "number" }, { "$ref": "#/$defs/color" }] },
                        "easing": {
                            "oneOf": [
                                { "enum": ["linear", "ease", "ease-in", "ease-out", "ease-in-out", "step-start", "step-end"] },
                                {
                                    "type": "object",
                                    "additionalProperties": false,
                                    "required": ["cubicBezier"],
                                    "properties": {
                                        "cubicBezier": { "type": "array", "items": { "type": "number" }, "minItems": 4, "maxItems": 4 }
                                    }
                                }
                            ]
                        }
                    }
                }
            }
        }
    })
}

fn build_slot_override_def() -> Value {
    json!({
        "type": "object",
        "additionalProperties": false,
        "properties": {
            "rect": { "$ref": "#/$defs/rect" },
            "size": { "$ref": "#/$defs/size" },
            "visible": { "type": "boolean" },
            "radius": { "$ref": "#/$defs/radii" },
            "fill": { "$ref": "#/$defs/paint" },
            "border": { "$ref": "#/$defs/border" },
            "fg": { "$ref": "#/$defs/color" },
            "accent": { "$ref": "#/$defs/color" },
            "secondaryFg": { "$ref": "#/$defs/color" },
            "barFill": { "$ref": "#/$defs/paint" },
            "trackFill": { "$ref": "#/$defs/paint" },
            "opacity": { "type": "number", "minimum": 0, "maximum": 1 },
            "fontSize": { "type": "number", "minimum": 6, "maximum": 48 },
            "fontWeight": { "type": "integer", "minimum": 100, "maximum": 900 },
            "letterSpacing": { "type": "number", "minimum": -8, "maximum": 16 },
            "shadows": { "type": "array", "maxItems": MINI_PLAYER_MAX_SHADOWS, "items": { "$ref": "#/$defs/shadow" } },
            "glows": { "type": "array", "maxItems": MINI_PLAYER_MAX_GLOWS, "items": { "$ref": "#/$defs/glow" } },
            "blur": { "type": "number", "minimum": 0, "maximum": MINI_PLAYER_MAX_BLUR },
            "backdropBlur": { "type": "number", "minimum": 0, "maximum": MINI_PLAYER_MAX_BLUR },
            "rotate": { "type": "number" },
            "clip": { "$ref": "#/$defs/clip" },
            "gloss": { "type": "boolean" },
            "hover": { "$ref": "#/$defs/slotStateStyle" },
            "pressed": { "$ref": "#/$defs/slotStateStyle" },
            "active": { "$ref": "#/$defs/slotStateStyle" },
            "playing": { "$ref": "#/$defs/slotStateStyle" },
            "paused": { "$ref": "#/$defs/slotStateStyle" },
            "animations": { "type": "array", "items": { "$ref": "#/$defs/animation" } }
        }
    })
}

fn build_slots_map_def() -> Value {
    let mut props = Map::new();
    for slot in MINI_PLAYER_SLOT_NAMES {
        props.insert((*slot).into(), json!({ "$ref": "#/$defs/slotOverride" }));
    }
    json!({ "type": "object", "additionalProperties": false, "properties": props })
}

fn build_decor_layer_def() -> Value {
    let common = |extra: Value, req: &[&str]| {
        let mut props = Map::new();
        props.insert("id".into(), json!({ "$ref": "#/$defs/layerId" }));
        props.insert(
            "opacity".into(),
            json!({ "type": "number", "minimum": 0, "maximum": 1 }),
        );
        props.insert("rotate".into(), json!({ "type": "number" }));
        props.insert(
            "scale".into(),
            json!({ "type": "number", "minimum": 0, "maximum": 4 }),
        );
        props.insert(
            "scaleX".into(),
            json!({ "type": "number", "minimum": 0, "maximum": 4 }),
        );
        props.insert(
            "scaleY".into(),
            json!({ "type": "number", "minimum": 0, "maximum": 4 }),
        );
        props.insert("translateX".into(), json!({ "type": "number" }));
        props.insert("translateY".into(), json!({ "type": "number" }));
        props.insert("clip".into(), json!({ "$ref": "#/$defs/clip" }));
        props.insert("shadows".into(), json!({ "type": "array", "maxItems": MINI_PLAYER_MAX_SHADOWS, "items": { "$ref": "#/$defs/shadow" } }));
        props.insert("glows".into(), json!({ "type": "array", "maxItems": MINI_PLAYER_MAX_GLOWS, "items": { "$ref": "#/$defs/glow" } }));
        props.insert(
            "blur".into(),
            json!({ "type": "number", "minimum": 0, "maximum": MINI_PLAYER_MAX_BLUR }),
        );
        props.insert(
            "backdropBlur".into(),
            json!({ "type": "number", "minimum": 0, "maximum": MINI_PLAYER_MAX_BLUR }),
        );
        props.insert("interactive".into(), json!({ "type": "boolean" }));
        props.insert("when".into(), json!({ "enum": ["playing", "paused", "normal", "game", "game-compact", "game-full", "click-through", "not-click-through"] }));
        props.insert("hover".into(), json!({ "$ref": "#/$defs/slotStateStyle" }));
        props.insert(
            "pressed".into(),
            json!({ "$ref": "#/$defs/slotStateStyle" }),
        );
        props.insert(
            "animations".into(),
            json!({ "type": "array", "items": { "$ref": "#/$defs/animation" } }),
        );
        if let Value::Object(map) = extra {
            for (k, v) in map {
                props.insert(k, v);
            }
        }
        let mut required = vec![json!("id"), json!("type")];
        for r in req {
            required.push(json!(r));
        }
        json!({ "type": "object", "additionalProperties": false, "required": required, "properties": props })
    };
    json!({
        "oneOf": [
            common(json!({ "type": { "enum": ["rect", "ellipse"] }, "rect": { "$ref": "#/$defs/rect" }, "fill": { "$ref": "#/$defs/paint" }, "border": { "$ref": "#/$defs/border" } }), &["rect"]),
            common(json!({ "type": { "const": "rounded-rect" }, "rect": { "$ref": "#/$defs/rect" }, "radius": { "$ref": "#/$defs/radii" }, "fill": { "$ref": "#/$defs/paint" }, "border": { "$ref": "#/$defs/border" } }), &["rect", "radius"]),
            common(json!({ "type": { "const": "path" }, "commands": { "type": "array", "minItems": 1, "maxItems": MINI_PLAYER_MAX_PATH_COMMANDS, "items": { "$ref": "#/$defs/pathCmd" } }, "fill": { "$ref": "#/$defs/paint" }, "stroke": { "$ref": "#/$defs/stroke" } }), &["commands"]),
            common(json!({ "type": { "const": "svg" }, "rect": { "$ref": "#/$defs/rect" }, "asset": { "$ref": "#/$defs/svgAsset" }, "tint": { "$ref": "#/$defs/color" }, "fit": { "enum": ["cover", "contain", "fill"] } }), &["rect", "asset"]),
            common(json!({ "type": { "const": "image" }, "rect": { "$ref": "#/$defs/rect" }, "asset": { "$ref": "#/$defs/rasterAsset" }, "fit": { "enum": ["cover", "contain", "fill"] }, "radius": { "$ref": "#/$defs/radii" } }), &["rect", "asset"]),
            common(json!({ "type": { "const": "text" }, "rect": { "$ref": "#/$defs/rect" }, "text": { "type": "string", "minLength": 1, "maxLength": MINI_PLAYER_MAX_TEXT_CHARS }, "size": { "type": "number", "minimum": 6, "maximum": 64 }, "weight": { "type": "integer", "minimum": 100, "maximum": 900 }, "italic": { "type": "boolean" }, "color": { "$ref": "#/$defs/color" }, "font": { "enum": ["theme", "sans-serif", "serif", "monospace"] }, "align": { "enum": ["left", "center", "right"] }, "letterSpacing": { "type": "number", "minimum": -8, "maximum": 16 }, "maxLines": { "type": "integer", "minimum": 1, "maximum": 4 } }), &["rect", "text", "size", "color"]),
            common(json!({ "type": { "const": "group" }, "bounds": { "$ref": "#/$defs/rect" }, "children": { "type": "array", "maxItems": MINI_PLAYER_MAX_LAYERS, "items": { "$ref": "#/$defs/decorLayer" } } }), &["children"])
        ]
    })
}

fn build_scene_state_def() -> Value {
    json!({
        "type": "object",
        "additionalProperties": false,
        "properties": {
            "window": { "$ref": "#/$defs/window" },
            "colors": { "$ref": "#/$defs/deckColors" },
            "slots": { "$ref": "#/$defs/slotsMap" },
            "decorUnder": { "type": "array", "maxItems": MINI_PLAYER_MAX_LAYERS, "items": { "$ref": "#/$defs/decorLayer" } },
            "decorOver": { "type": "array", "maxItems": MINI_PLAYER_MAX_LAYERS, "items": { "$ref": "#/$defs/decorLayer" } },
            "hideDecor": { "type": "array", "items": { "$ref": "#/$defs/layerId" } }
        }
    })
}
