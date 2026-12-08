use serde_json::{Value, json};

use crate::mini_player::color::PALETTE_KEY_PATTERN;
use crate::mini_player::limits::{
    MINI_PLAYER_MAX_LAYERS, MINI_PLAYER_MAX_PALETTE_ENTRIES, MINI_PLAYER_SCHEMA_VERSION,
};
use crate::mini_player::schema_defs::build_schema_defs;

pub fn mini_player_schema_json() -> Value {
    json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "$id": "https://raw.githubusercontent.com/zxcloli666/SoundCloud-Desktop/main/themes/mini-player.schema.json",
        "title": "SoundCloud Desktop mini-player theme",
        "type": "object",
        "additionalProperties": false,
        "required": ["version"],
        "properties": {
            "$schema": { "type": "string" },
            "version": { "const": MINI_PLAYER_SCHEMA_VERSION },
            "slotsMode": { "enum": ["overlay", "explicit"] },
            "palette": {
                "type": "object",
                "maxProperties": MINI_PLAYER_MAX_PALETTE_ENTRIES,
                "additionalProperties": false,
                "patternProperties": {
                    PALETTE_KEY_PATTERN: { "$ref": "#/$defs/hexColor" }
                }
            },
            "window": { "$ref": "#/$defs/window" },
            "colors": { "$ref": "#/$defs/deckColors" },
            "slots": { "$ref": "#/$defs/slotsMap" },
            "decorUnder": {
                "type": "array",
                "maxItems": MINI_PLAYER_MAX_LAYERS,
                "items": { "$ref": "#/$defs/decorLayer" }
            },
            "decorOver": {
                "type": "array",
                "maxItems": MINI_PLAYER_MAX_LAYERS,
                "items": { "$ref": "#/$defs/decorLayer" }
            },
            "states": {
                "type": "object",
                "additionalProperties": false,
                "properties": {
                    "playing": { "$ref": "#/$defs/sceneStateOverride" },
                    "paused": { "$ref": "#/$defs/sceneStateOverride" },
                    "game": { "$ref": "#/$defs/sceneStateOverride" },
                    "gameCompact": { "$ref": "#/$defs/sceneStateOverride" },
                    "gameFull": { "$ref": "#/$defs/sceneStateOverride" },
                    "clickThrough": { "$ref": "#/$defs/sceneStateOverride" }
                }
            }
        },
        "$defs": build_schema_defs()
    })
}

pub fn mini_player_schema_string() -> String {
    let mut s = serde_json::to_string_pretty(&mini_player_schema_json()).unwrap_or_default();
    s.push('\n');
    s
}
