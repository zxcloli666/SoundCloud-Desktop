use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::mini_player::types_layer::{DecorLayer, PathCmd};
use crate::mini_player::types_slot::{DeckColorsOverride, SlotOverride};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MiniPlayerTheme {
    #[serde(rename = "$schema", default, skip_serializing_if = "Option::is_none")]
    pub schema: Option<String>,
    pub version: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slots_mode: Option<SlotsMode>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub palette: BTreeMap<String, String>,
    #[serde(default)]
    pub window: WindowSpec,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub colors: Option<DeckColorsOverride>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub slots: BTreeMap<String, SlotOverride>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub decor_under: Vec<DecorLayer>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub decor_over: Vec<DecorLayer>,
    #[serde(default)]
    pub states: ThemeStates,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SlotsMode {
    #[default]
    Overlay,
    Explicit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum WindowMaterialSpec {
    None,
    Acrylic,
    Vibrancy,
    Auto,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RadiiSpec {
    Uniform(f32),
    PerCorner([f32; 4]),
}

impl RadiiSpec {
    pub fn corners(&self) -> [f32; 4] {
        match *self {
            Self::Uniform(r) => [r, r, r, r],
            Self::PerCorner(arr) => arr,
        }
    }

    pub fn max_radius(&self) -> f32 {
        self.corners().into_iter().fold(0.0_f32, f32::max)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum BleedSpec {
    Uniform(f32),
    Edges(BleedEdges),
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BleedEdges {
    #[serde(default)]
    pub top: f32,
    #[serde(default)]
    pub right: f32,
    #[serde(default)]
    pub bottom: f32,
    #[serde(default)]
    pub left: f32,
}

impl BleedSpec {
    pub fn edges(&self) -> BleedEdges {
        match *self {
            Self::Uniform(v) => BleedEdges {
                top: v,
                right: v,
                bottom: v,
                left: v,
            },
            Self::Edges(e) => e,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case", deny_unknown_fields)]
pub enum WindowShape {
    RoundedRect { radius: RadiiSpec },
    Rect,
    Pill,
    Path { commands: Vec<PathCmd> },
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct WindowSpec {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub material: Option<WindowMaterialSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shape: Option<WindowShape>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bleed: Option<BleedSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fill: Option<PaintSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub border: Option<BorderSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shadows: Option<Vec<ShadowSpec>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub glows: Option<Vec<GlowSpec>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_aura: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_default_rim: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_top_sheen: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_divider: Option<bool>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RectSpec {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SizeSpec {
    pub width: f32,
    pub height: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GradientStopSpec {
    pub offset: f32,
    pub color: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ImageFitSpec {
    #[default]
    Cover,
    Contain,
    Fill,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum PaintSpec {
    Color(String),
    Complex(ComplexPaintSpec),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case", deny_unknown_fields)]
pub enum ComplexPaintSpec {
    None,
    Solid {
        color: String,
    },
    Linear {
        start: [f32; 2],
        end: [f32; 2],
        stops: Vec<GradientStopSpec>,
    },
    Radial {
        center: [f32; 2],
        radius: f32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        focal: Option<[f32; 2]>,
        stops: Vec<GradientStopSpec>,
    },
    Image {
        asset: String,
        #[serde(default)]
        fit: ImageFitSpec,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        opacity: Option<f32>,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DashSpec {
    pub intervals: Vec<f32>,
    #[serde(default)]
    pub phase: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BorderSpec {
    pub width: f32,
    pub paint: PaintSpec,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dash: Option<DashSpec>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ShadowSpec {
    #[serde(default)]
    pub offset_x: f32,
    #[serde(default)]
    pub offset_y: f32,
    pub blur: f32,
    #[serde(default)]
    pub spread: f32,
    pub color: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GlowSpec {
    pub radius: f32,
    #[serde(default)]
    pub spread: f32,
    pub color: String,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ThemeStates {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub playing: Option<SceneStateOverride>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paused: Option<SceneStateOverride>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub game: Option<SceneStateOverride>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub game_compact: Option<SceneStateOverride>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub game_full: Option<SceneStateOverride>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub click_through: Option<SceneStateOverride>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SceneStateOverride {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub window: Option<WindowSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub colors: Option<DeckColorsOverride>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub slots: BTreeMap<String, SlotOverride>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decor_under: Option<Vec<DecorLayer>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decor_over: Option<Vec<DecorLayer>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hide_decor: Vec<String>,
}
