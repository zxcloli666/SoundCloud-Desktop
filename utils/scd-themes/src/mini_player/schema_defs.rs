use serde_json::{Map, Value, json};

use crate::mini_player::color::{COLOR_SPEC_PATTERN, PALETTE_KEY_PATTERN};
use crate::mini_player::limits::{
    MINI_PLAYER_MAX_BLEED, MINI_PLAYER_MAX_GLOWS, MINI_PLAYER_MAX_HEIGHT,
    MINI_PLAYER_MAX_PATH_COMMANDS, MINI_PLAYER_MAX_SHADOW_BLUR, MINI_PLAYER_MAX_SHADOWS,
    MINI_PLAYER_MAX_WIDTH, MINI_PLAYER_MIN_HEIGHT, MINI_PLAYER_MIN_WIDTH, WINDOW_MATERIALS,
};
use crate::mini_player::schema_layers::insert_layer_defs;

pub(crate) fn build_schema_defs() -> Map<String, Value> {
    let mut defs = Map::new();
    defs.insert(
        "color".into(),
        json!({ "type": "string", "pattern": COLOR_SPEC_PATTERN }),
    );
    defs.insert(
        "hexColor".into(),
        json!({ "type": "string", "pattern": "^#(?:[0-9a-fA-F]{6}|[0-9a-fA-F]{8})$" }),
    );
    defs.insert(
        "paletteKey".into(),
        json!({ "type": "string", "pattern": PALETTE_KEY_PATTERN }),
    );
    defs.insert(
        "svgAsset".into(),
        json!({ "type": "string", "pattern": "^[a-z0-9][a-z0-9_-]{0,47}\\.svg$" }),
    );
    defs.insert(
        "rasterAsset".into(),
        json!({ "type": "string", "pattern": "^[a-z0-9][a-z0-9_-]{0,47}\\.(png|jpg|jpeg|webp)$" }),
    );
    defs.insert(
        "layerId".into(),
        json!({ "type": "string", "pattern": "^[a-z0-9][a-z0-9_-]{0,47}$" }),
    );
    defs.insert("rect".into(), build_rect_def());
    defs.insert("size".into(), build_size_def());
    defs.insert("radii".into(), build_radii_def());
    defs.insert("bleed".into(), build_bleed_def());
    defs.insert(
        "point".into(),
        json!({ "type": "array", "items": { "type": "number" }, "minItems": 2, "maxItems": 2 }),
    );
    defs.insert("gradientStop".into(), build_gradient_stop_def());
    defs.insert("paint".into(), build_paint_def());
    defs.insert("dash".into(), build_dash_def());
    defs.insert("border".into(), build_border_def());
    defs.insert("stroke".into(), build_stroke_def());
    defs.insert("shadow".into(), build_shadow_def());
    defs.insert("glow".into(), build_glow_def());
    defs.insert("pathCmd".into(), build_path_cmd_def());
    defs.insert("clip".into(), build_clip_def());
    defs.insert("windowShape".into(), build_window_shape_def());
    defs.insert("window".into(), build_window_def());
    insert_layer_defs(&mut defs);
    defs
}

fn build_rect_def() -> Value {
    json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["x", "y", "width", "height"],
        "properties": {
            "x": { "type": "number" },
            "y": { "type": "number" },
            "width": { "type": "number", "exclusiveMinimum": 0 },
            "height": { "type": "number", "exclusiveMinimum": 0 }
        }
    })
}

fn build_size_def() -> Value {
    json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["width", "height"],
        "properties": {
            "width": { "type": "number", "exclusiveMinimum": 0 },
            "height": { "type": "number", "exclusiveMinimum": 0 }
        }
    })
}

fn build_radii_def() -> Value {
    json!({
        "oneOf": [
            { "type": "number", "minimum": 0, "maximum": 999 },
            { "type": "array", "items": { "type": "number", "minimum": 0, "maximum": 999 }, "minItems": 4, "maxItems": 4 }
        ]
    })
}

fn build_bleed_def() -> Value {
    let edge = json!({ "type": "number", "minimum": 0, "maximum": MINI_PLAYER_MAX_BLEED });
    json!({
        "oneOf": [
            edge,
            {
                "type": "object",
                "additionalProperties": false,
                "properties": { "top": edge, "right": edge, "bottom": edge, "left": edge }
            }
        ]
    })
}

fn build_gradient_stop_def() -> Value {
    json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["offset", "color"],
        "properties": {
            "offset": { "type": "number", "minimum": 0, "maximum": 1 },
            "color": { "$ref": "#/$defs/color" }
        }
    })
}

fn build_paint_def() -> Value {
    let stops = json!({ "type": "array", "minItems": 2, "maxItems": 12, "items": { "$ref": "#/$defs/gradientStop" } });
    json!({
        "oneOf": [
            { "$ref": "#/$defs/color" },
            { "type": "object", "additionalProperties": false, "required": ["type"], "properties": { "type": { "const": "none" } } },
            { "type": "object", "additionalProperties": false, "required": ["type", "color"], "properties": { "type": { "const": "solid" }, "color": { "$ref": "#/$defs/color" } } },
            { "type": "object", "additionalProperties": false, "required": ["type", "start", "end", "stops"], "properties": { "type": { "const": "linear" }, "start": { "$ref": "#/$defs/point" }, "end": { "$ref": "#/$defs/point" }, "stops": stops } },
            { "type": "object", "additionalProperties": false, "required": ["type", "center", "radius", "stops"], "properties": { "type": { "const": "radial" }, "center": { "$ref": "#/$defs/point" }, "radius": { "type": "number", "exclusiveMinimum": 0 }, "focal": { "$ref": "#/$defs/point" }, "stops": stops } },
            { "type": "object", "additionalProperties": false, "required": ["type", "asset"], "properties": { "type": { "const": "image" }, "asset": { "$ref": "#/$defs/rasterAsset" }, "fit": { "enum": ["cover", "contain", "fill"] }, "opacity": { "type": "number", "minimum": 0, "maximum": 1 } } }
        ]
    })
}

fn build_dash_def() -> Value {
    json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["intervals"],
        "properties": {
            "intervals": { "type": "array", "minItems": 1, "maxItems": 8, "items": { "type": "number", "exclusiveMinimum": 0 } },
            "phase": { "type": "number" }
        }
    })
}

fn build_border_def() -> Value {
    json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["width", "paint"],
        "properties": {
            "width": { "type": "number", "minimum": 0, "maximum": 16 },
            "paint": { "$ref": "#/$defs/paint" },
            "dash": { "$ref": "#/$defs/dash" }
        }
    })
}

fn build_stroke_def() -> Value {
    json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["width", "paint"],
        "properties": {
            "width": { "type": "number", "minimum": 0, "maximum": 24 },
            "paint": { "$ref": "#/$defs/paint" },
            "cap": { "enum": ["butt", "round", "square"] },
            "join": { "enum": ["miter", "round", "bevel"] },
            "dash": { "$ref": "#/$defs/dash" }
        }
    })
}

fn build_shadow_def() -> Value {
    json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["blur", "color"],
        "properties": {
            "offsetX": { "type": "number" },
            "offsetY": { "type": "number" },
            "blur": { "type": "number", "minimum": 0, "maximum": MINI_PLAYER_MAX_SHADOW_BLUR },
            "spread": { "type": "number", "minimum": -20, "maximum": 20 },
            "color": { "$ref": "#/$defs/color" }
        }
    })
}

fn build_glow_def() -> Value {
    json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["radius", "color"],
        "properties": {
            "radius": { "type": "number", "minimum": 0, "maximum": MINI_PLAYER_MAX_SHADOW_BLUR },
            "spread": { "type": "number", "minimum": -20, "maximum": 20 },
            "color": { "$ref": "#/$defs/color" }
        }
    })
}

fn build_path_cmd_def() -> Value {
    json!({
        "oneOf": [
            { "type": "object", "additionalProperties": false, "required": ["op", "x", "y"], "properties": { "op": { "enum": ["move", "line"] }, "x": { "type": "number" }, "y": { "type": "number" } } },
            { "type": "object", "additionalProperties": false, "required": ["op", "cx", "cy", "x", "y"], "properties": { "op": { "const": "quad" }, "cx": { "type": "number" }, "cy": { "type": "number" }, "x": { "type": "number" }, "y": { "type": "number" } } },
            { "type": "object", "additionalProperties": false, "required": ["op", "c1x", "c1y", "c2x", "c2y", "x", "y"], "properties": { "op": { "const": "cubic" }, "c1x": { "type": "number" }, "c1y": { "type": "number" }, "c2x": { "type": "number" }, "c2y": { "type": "number" }, "x": { "type": "number" }, "y": { "type": "number" } } },
            { "type": "object", "additionalProperties": false, "required": ["op"], "properties": { "op": { "const": "close" } } }
        ]
    })
}

fn build_clip_def() -> Value {
    let cmds = json!({ "type": "array", "minItems": 1, "maxItems": MINI_PLAYER_MAX_PATH_COMMANDS, "items": { "$ref": "#/$defs/pathCmd" } });
    json!({
        "oneOf": [
            { "type": "object", "additionalProperties": false, "required": ["type"], "properties": { "type": { "const": "chassis" } } },
            { "type": "object", "additionalProperties": false, "required": ["type", "rect"], "properties": { "type": { "const": "rect" }, "rect": { "$ref": "#/$defs/rect" } } },
            { "type": "object", "additionalProperties": false, "required": ["type", "rect", "radius"], "properties": { "type": { "const": "rounded-rect" }, "rect": { "$ref": "#/$defs/rect" }, "radius": { "$ref": "#/$defs/radii" } } },
            { "type": "object", "additionalProperties": false, "required": ["type", "commands"], "properties": { "type": { "const": "path" }, "commands": cmds } }
        ]
    })
}

fn build_window_shape_def() -> Value {
    let cmds = json!({ "type": "array", "minItems": 1, "maxItems": MINI_PLAYER_MAX_PATH_COMMANDS, "items": { "$ref": "#/$defs/pathCmd" } });
    json!({
        "oneOf": [
            { "type": "object", "additionalProperties": false, "required": ["type", "radius"], "properties": { "type": { "const": "rounded-rect" }, "radius": { "$ref": "#/$defs/radii" } } },
            { "type": "object", "additionalProperties": false, "required": ["type"], "properties": { "type": { "enum": ["rect", "pill"] } } },
            { "type": "object", "additionalProperties": false, "required": ["type", "commands"], "properties": { "type": { "const": "path" }, "commands": cmds } }
        ]
    })
}

fn build_window_def() -> Value {
    json!({
        "type": "object",
        "additionalProperties": false,
        "properties": {
            "width": { "type": "number", "minimum": MINI_PLAYER_MIN_WIDTH, "maximum": MINI_PLAYER_MAX_WIDTH },
            "height": { "type": "number", "minimum": MINI_PLAYER_MIN_HEIGHT, "maximum": MINI_PLAYER_MAX_HEIGHT },
            "material": { "enum": WINDOW_MATERIALS },
            "shape": { "$ref": "#/$defs/windowShape" },
            "bleed": { "$ref": "#/$defs/bleed" },
            "fill": { "$ref": "#/$defs/paint" },
            "border": { "$ref": "#/$defs/border" },
            "shadows": { "type": "array", "maxItems": MINI_PLAYER_MAX_SHADOWS, "items": { "$ref": "#/$defs/shadow" } },
            "glows": { "type": "array", "maxItems": MINI_PLAYER_MAX_GLOWS, "items": { "$ref": "#/$defs/glow" } },
            "showAura": { "type": "boolean" },
            "showDefaultRim": { "type": "boolean" },
            "showTopSheen": { "type": "boolean" },
            "showDivider": { "type": "boolean" }
        }
    })
}
