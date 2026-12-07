use serde::{Deserialize, Serialize};

use crate::color::{ColorRef, Paint};
use crate::geom::Transform2D;
use crate::path::ClipShape;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DashPattern {
    pub intervals: Vec<f32>,
    pub phase: f32,
}

impl DashPattern {
    pub fn new(intervals: Vec<f32>, phase: f32) -> Self {
        Self { intervals, phase }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum LineCap {
    #[default]
    Butt,
    Round,
    Square,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum LineJoin {
    #[default]
    Miter,
    Round,
    Bevel,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Border {
    pub width: f32,
    pub paint: Paint,
    pub dash: Option<DashPattern>,
}

impl Border {
    pub fn solid(width: f32, color: impl Into<ColorRef>) -> Self {
        Self {
            width,
            paint: Paint::Solid(color.into()),
            dash: None,
        }
    }

    pub fn dashed(width: f32, color: impl Into<ColorRef>, dash: DashPattern) -> Self {
        Self {
            width,
            paint: Paint::Solid(color.into()),
            dash: Some(dash),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StrokeStyle {
    pub width: f32,
    pub paint: Paint,
    pub cap: LineCap,
    pub join: LineJoin,
    pub dash: Option<DashPattern>,
}

impl StrokeStyle {
    pub fn solid(width: f32, color: impl Into<ColorRef>) -> Self {
        Self {
            width,
            paint: Paint::Solid(color.into()),
            cap: LineCap::Round,
            join: LineJoin::Round,
            dash: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Shadow {
    pub offset_x: f32,
    pub offset_y: f32,
    pub blur: f32,
    pub spread: f32,
    pub color: ColorRef,
}

impl Shadow {
    pub fn new(
        offset_x: f32,
        offset_y: f32,
        blur: f32,
        spread: f32,
        color: impl Into<ColorRef>,
    ) -> Self {
        Self {
            offset_x,
            offset_y,
            blur: blur.max(0.0),
            spread,
            color: color.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Glow {
    pub radius: f32,
    pub spread: f32,
    pub color: ColorRef,
}

impl Glow {
    pub fn new(radius: f32, spread: f32, color: impl Into<ColorRef>) -> Self {
        Self {
            radius: radius.max(0.0),
            spread,
            color: color.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LayerStyle {
    pub opacity: f32,
    pub transform: Transform2D,
    pub clip: Option<ClipShape>,
    pub shadows: Vec<Shadow>,
    pub glows: Vec<Glow>,
    pub blur: f32,
    pub backdrop_blur: f32,
    pub visible: bool,
}

impl Default for LayerStyle {
    fn default() -> Self {
        Self {
            opacity: 1.0,
            transform: Transform2D::IDENTITY,
            clip: None,
            shadows: Vec::new(),
            glows: Vec::new(),
            blur: 0.0,
            backdrop_blur: 0.0,
            visible: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct StateOverride {
    pub opacity: Option<f32>,
    pub scale: Option<f32>,
    pub translate_x: Option<f32>,
    pub translate_y: Option<f32>,
    pub fill: Option<Paint>,
    pub border: Option<Border>,
    pub glow: Option<Glow>,
    pub text_color: Option<ColorRef>,
    pub svg_tint: Option<ColorRef>,
}
