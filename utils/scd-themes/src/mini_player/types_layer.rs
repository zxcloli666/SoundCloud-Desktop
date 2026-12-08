use serde::{Deserialize, Serialize};

use crate::mini_player::types::{
    BorderSpec, ComplexPaintSpec, DashSpec, GlowSpec, ImageFitSpec, PaintSpec, RadiiSpec, RectSpec,
    ShadowSpec,
};
pub use crate::mini_player::types_anim::{
    AnimPropertySpec, AnimSpec, EasingPreset, EasingSpec, KeyframeSpec, KeyframeValueSpec,
    RepeatKeyword, RepeatSpec,
};
use crate::mini_player::types_slot::SlotStateStyle;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LineCapSpec {
    #[default]
    Butt,
    Round,
    Square,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LineJoinSpec {
    #[default]
    Miter,
    Round,
    Bevel,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct StrokeSpec {
    pub width: f32,
    pub paint: PaintSpec,
    #[serde(default)]
    pub cap: LineCapSpec,
    #[serde(default)]
    pub join: LineJoinSpec,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dash: Option<DashSpec>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "kebab-case", deny_unknown_fields)]
pub enum PathCmd {
    Move {
        x: f32,
        y: f32,
    },
    Line {
        x: f32,
        y: f32,
    },
    Quad {
        cx: f32,
        cy: f32,
        x: f32,
        y: f32,
    },
    Cubic {
        c1x: f32,
        c1y: f32,
        c2x: f32,
        c2y: f32,
        x: f32,
        y: f32,
    },
    Close,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case", deny_unknown_fields)]
pub enum ClipSpec {
    Chassis,
    Rect { rect: RectSpec },
    RoundedRect { rect: RectSpec, radius: RadiiSpec },
    Path { commands: Vec<PathCmd> },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum FontFamilySpec {
    #[default]
    Theme,
    SansSerif,
    Serif,
    Monospace,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TextAlignSpec {
    #[default]
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LayerCondition {
    Playing,
    Paused,
    Normal,
    Game,
    GameCompact,
    GameFull,
    ClickThrough,
    NotClickThrough,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "kebab-case",
    rename_all_fields = "camelCase"
)]
pub enum DecorKind {
    Rect {
        rect: RectSpec,
        #[serde(default = "default_none_paint")]
        fill: PaintSpec,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        border: Option<BorderSpec>,
    },
    RoundedRect {
        rect: RectSpec,
        radius: RadiiSpec,
        #[serde(default = "default_none_paint")]
        fill: PaintSpec,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        border: Option<BorderSpec>,
    },
    Ellipse {
        rect: RectSpec,
        #[serde(default = "default_none_paint")]
        fill: PaintSpec,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        border: Option<BorderSpec>,
    },
    Path {
        commands: Vec<PathCmd>,
        #[serde(default = "default_none_paint")]
        fill: PaintSpec,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        stroke: Option<StrokeSpec>,
    },
    Svg {
        rect: RectSpec,
        asset: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        tint: Option<String>,
        #[serde(default)]
        fit: ImageFitSpec,
    },
    Image {
        rect: RectSpec,
        asset: String,
        #[serde(default)]
        fit: ImageFitSpec,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        radius: Option<RadiiSpec>,
    },
    Text {
        rect: RectSpec,
        text: String,
        size: f32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        weight: Option<u16>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        italic: Option<bool>,
        color: String,
        #[serde(default)]
        font: FontFamilySpec,
        #[serde(default)]
        align: TextAlignSpec,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        letter_spacing: Option<f32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max_lines: Option<usize>,
    },
    Group {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        bounds: Option<RectSpec>,
        children: Vec<DecorLayer>,
    },
}

fn default_none_paint() -> PaintSpec {
    PaintSpec::Complex(ComplexPaintSpec::None)
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DecorLayer {
    pub id: String,
    #[serde(flatten)]
    pub kind: DecorKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opacity: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rotate: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scale: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scale_x: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scale_y: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub translate_x: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub translate_y: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clip: Option<ClipSpec>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shadows: Vec<ShadowSpec>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub glows: Vec<GlowSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blur: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub backdrop_blur: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub interactive: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<LayerCondition>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hover: Option<SlotStateStyle>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pressed: Option<SlotStateStyle>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub animations: Vec<AnimSpec>,
}
