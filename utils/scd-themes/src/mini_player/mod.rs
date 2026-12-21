pub mod color;
pub mod limits;
pub mod schema;
mod schema_defs;
mod schema_layers;
pub mod types;
pub mod types_anim;
pub mod types_layer;
pub mod types_slot;
pub mod validate;
mod validate_anim;
pub mod validate_assets;
mod validate_decor;
mod validate_hits;
mod validate_paint;
pub mod validate_previews;
mod validate_props;
mod validate_slots;

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub use crate::mini_player::color::{ParsedColor, parse_color_spec, parse_hex_rgba};
pub use crate::mini_player::limits::{
    COMPACT_DEFAULT_RECTS, DEFAULT_COMPACT_HEIGHT, DEFAULT_COMPACT_RADIUS, DEFAULT_COMPACT_WIDTH,
    DEFAULT_FULL_HEIGHT, DEFAULT_FULL_RADIUS, DEFAULT_FULL_WIDTH, FULL_DEFAULT_RECTS,
    MINI_PLAYER_FILE_NAME, MINI_PLAYER_MAX_ANIM_DURATION_MS, MINI_PLAYER_MAX_ANIMATIONS,
    MINI_PLAYER_MAX_ASSET_BYTES, MINI_PLAYER_MAX_ASSETS, MINI_PLAYER_MAX_ASSETS_TOTAL_BYTES,
    MINI_PLAYER_MAX_BLEED, MINI_PLAYER_MAX_BLUR, MINI_PLAYER_MAX_BYTES,
    MINI_PLAYER_MAX_DEFINED_LAYERS, MINI_PLAYER_MAX_GLOWS, MINI_PLAYER_MAX_GROUP_DEPTH,
    MINI_PLAYER_MAX_HEIGHT, MINI_PLAYER_MAX_IMAGE_SIDE, MINI_PLAYER_MAX_KEYFRAMES,
    MINI_PLAYER_MAX_LAYERS, MINI_PLAYER_MAX_PALETTE_ENTRIES, MINI_PLAYER_MAX_PATH_COMMANDS,
    MINI_PLAYER_MAX_SHADOW_BLUR, MINI_PLAYER_MAX_SHADOWS, MINI_PLAYER_MAX_TEXT_CHARS,
    MINI_PLAYER_MAX_WIDTH, MINI_PLAYER_MIN_ANIM_DURATION_MS, MINI_PLAYER_MIN_HEIGHT,
    MINI_PLAYER_MIN_WIDTH, MINI_PLAYER_SCHEMA_VERSION, MINI_PLAYER_SLOT_NAMES,
    MINI_PREVIEW_GAME_NAME, MINI_PREVIEW_MAX_BYTES, MINI_PREVIEW_MAX_SIDE, MINI_PREVIEW_MIN_SIDE,
    MINI_PREVIEW_NORMAL_NAME, REQUIRED_SLOTS,
};
pub use crate::mini_player::schema::{mini_player_schema_json, mini_player_schema_string};
pub use crate::mini_player::types::{
    BleedEdges, BleedSpec, BorderSpec, ComplexPaintSpec, DashSpec, GlowSpec, GradientStopSpec,
    ImageFitSpec, MiniPlayerTheme, PaintSpec, RadiiSpec, RectSpec, SceneStateOverride, ShadowSpec,
    SizeSpec, SlotsMode, ThemeStates, WindowMaterialSpec, WindowShape, WindowSpec,
};
pub use crate::mini_player::types_layer::{
    AnimPropertySpec, AnimSpec, ClipSpec, DecorKind, DecorLayer, EasingPreset, EasingSpec,
    FontFamilySpec, KeyframeSpec, KeyframeValueSpec, LayerCondition, LineCapSpec, LineJoinSpec,
    PathCmd, RepeatKeyword, RepeatSpec, StrokeSpec, TextAlignSpec,
};
pub use crate::mini_player::types_slot::{DeckColorsOverride, SlotOverride, SlotStateStyle};
pub use crate::mini_player::validate::{parse_mini_player_json, validate_theme_structure};
pub use crate::mini_player::validate_assets::{
    MiniPlayerAssetKind, collect_theme_assets, validate_theme_assets,
};
pub use crate::mini_player::validate_previews::{
    MiniPlayerBundleReport, validate_mini_player_bundle_dir, validate_mini_preview_bytes,
};

pub const MINI_PLAYER_KEY: &str = "themes.mini_player";

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ActiveMiniPlayerSlice {
    pub theme_id: Option<String>,
    pub hash: Option<String>,
    pub revision: u64,
    pub active: bool,
    pub error: Option<String>,
}

#[derive(Debug, Clone)]
pub struct LoadedMiniPlayerTheme {
    pub theme_id: String,
    pub hash: String,
    pub revision: u64,
    pub theme: MiniPlayerTheme,
    pub assets: BTreeMap<String, Vec<u8>>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct MiniPlayerValidationReport {
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
    pub assets: Vec<String>,
}

pub fn validate_mini_player_bytes<F>(
    bytes: &[u8],
    read_asset: F,
) -> (Option<MiniPlayerTheme>, MiniPlayerValidationReport)
where
    F: FnMut(&str) -> Option<Vec<u8>>,
{
    let theme = match parse_mini_player_json(bytes) {
        Ok(t) => t,
        Err(errors) => {
            return (
                None,
                MiniPlayerValidationReport {
                    errors,
                    warnings: Vec::new(),
                    assets: Vec::new(),
                },
            );
        }
    };
    let mut errors = validate_theme_structure(&theme);
    let (assets, asset_errors, warnings) = validate_theme_assets(&theme, read_asset);
    errors.extend(asset_errors);
    let ok_theme = errors.is_empty().then_some(theme);
    (
        ok_theme,
        MiniPlayerValidationReport {
            errors,
            warnings,
            assets,
        },
    )
}

pub fn validate_mini_player_dir(
    dir: &Path,
) -> (Option<MiniPlayerTheme>, MiniPlayerValidationReport) {
    let path = dir.join(MINI_PLAYER_FILE_NAME);
    let bytes = match std::fs::read(&path) {
        Ok(b) => b,
        Err(err) => {
            return (
                None,
                MiniPlayerValidationReport {
                    errors: vec![format!("cannot read {MINI_PLAYER_FILE_NAME}: {err}")],
                    warnings: Vec::new(),
                    assets: Vec::new(),
                },
            );
        }
    };
    let assets_dir = dir.join("assets");
    validate_mini_player_bytes(&bytes, |name| std::fs::read(assets_dir.join(name)).ok())
}

pub fn load_validated_mini_player<F>(
    theme_id: String,
    hash: String,
    revision: u64,
    bytes: &[u8],
    mut read_asset: F,
) -> Result<LoadedMiniPlayerTheme, String>
where
    F: FnMut(&str) -> Option<Vec<u8>>,
{
    let mut cache: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    let (parsed, report) = validate_mini_player_bytes(bytes, |name| {
        if let Some(existing) = cache.get(name) {
            return Some(existing.clone());
        }
        let data = read_asset(name)?;
        cache.insert(name.to_owned(), data.clone());
        Some(data)
    });
    if let Some(first) = report.errors.first() {
        return Err(first.clone());
    }
    let Some(theme) = parsed else {
        return Err("mini-player.json failed validation".to_owned());
    };
    Ok(LoadedMiniPlayerTheme {
        theme_id,
        hash,
        revision,
        theme,
        assets: cache,
    })
}
