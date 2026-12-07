use serde::{Deserialize, Serialize};

use crate::color::ColorRef;
use crate::geom::Rect;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum FontFamily {
    #[default]
    SansSerif,
    Serif,
    Monospace,
    Named(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct FontWeight(pub u16);

impl FontWeight {
    pub const LIGHT: Self = Self(300);
    pub const NORMAL: Self = Self(400);
    pub const MEDIUM: Self = Self(500);
    pub const SEMIBOLD: Self = Self(600);
    pub const BOLD: Self = Self(700);
    pub const EXTRABOLD: Self = Self(800);
}

impl Default for FontWeight {
    fn default() -> Self {
        Self::NORMAL
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum TextAlign {
    #[default]
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum TextOverflow {
    Clip,
    #[default]
    Ellipsis,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TextLayer {
    pub text: String,
    pub rect: Rect,
    pub font: FontFamily,
    pub size: f32,
    pub weight: FontWeight,
    pub italic: bool,
    pub letter_spacing: f32,
    pub line_height: Option<f32>,
    pub color: ColorRef,
    pub align: TextAlign,
    pub max_lines: Option<usize>,
    pub overflow: TextOverflow,
}

impl TextLayer {
    pub fn new(text: impl Into<String>, rect: Rect, size: f32, color: impl Into<ColorRef>) -> Self {
        Self {
            text: text.into(),
            rect,
            font: FontFamily::SansSerif,
            size,
            weight: FontWeight::NORMAL,
            italic: false,
            letter_spacing: 0.0,
            line_height: None,
            color: color.into(),
            align: TextAlign::Left,
            max_lines: Some(1),
            overflow: TextOverflow::Ellipsis,
        }
    }

    pub fn multiline(
        text: impl Into<String>,
        rect: Rect,
        size: f32,
        color: impl Into<ColorRef>,
        max_lines: usize,
    ) -> Self {
        Self {
            max_lines: Some(max_lines),
            ..Self::new(text, rect, size, color)
        }
    }
}
