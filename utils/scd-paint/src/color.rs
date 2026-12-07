use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::error::PaintError;
use crate::geom::Point;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub const TRANSPARENT: Self = Self::rgba(0, 0, 0, 0);
    pub const BLACK: Self = Self::rgb(0, 0, 0);
    pub const WHITE: Self = Self::rgb(255, 255, 255);

    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    pub fn from_hex(input: &str) -> Result<Self, PaintError> {
        let s = input.trim().strip_prefix('#').unwrap_or(input.trim());
        match s.len() {
            6 => {
                let r = parse_hex_byte(&s[0..2], input)?;
                let g = parse_hex_byte(&s[2..4], input)?;
                let b = parse_hex_byte(&s[4..6], input)?;
                Ok(Self::rgb(r, g, b))
            }
            8 => {
                let r = parse_hex_byte(&s[0..2], input)?;
                let g = parse_hex_byte(&s[2..4], input)?;
                let b = parse_hex_byte(&s[4..6], input)?;
                let a = parse_hex_byte(&s[6..8], input)?;
                Ok(Self::rgba(r, g, b, a))
            }
            3 => {
                let r = parse_hex_nibble(&s[0..1], input)?;
                let g = parse_hex_nibble(&s[1..2], input)?;
                let b = parse_hex_nibble(&s[2..3], input)?;
                Ok(Self::rgb(r * 17, g * 17, b * 17))
            }
            _ => Err(PaintError::InvalidColor(input.to_string())),
        }
    }

    pub fn with_alpha(self, alpha: f32) -> Self {
        let a = (f32::from(self.a) * alpha.clamp(0.0, 1.0)).round() as u8;
        Self { a, ..self }
    }

    pub fn lerp(self, other: Self, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        let mix = |a: u8, b: u8| -> u8 {
            (f32::from(a) + (f32::from(b) - f32::from(a)) * t).round() as u8
        };
        Self::rgba(
            mix(self.r, other.r),
            mix(self.g, other.g),
            mix(self.b, other.b),
            mix(self.a, other.a),
        )
    }

    pub fn to_skia(self) -> tiny_skia::Color {
        tiny_skia::Color::from_rgba8(self.r, self.g, self.b, self.a)
    }

    pub fn to_premul_rgba(self) -> [u8; 4] {
        let a = u16::from(self.a);
        let r = ((u16::from(self.r) * a + 127) / 255) as u8;
        let g = ((u16::from(self.g) * a + 127) / 255) as u8;
        let b = ((u16::from(self.b) * a + 127) / 255) as u8;
        [r, g, b, self.a]
    }
}

fn parse_hex_byte(s: &str, raw: &str) -> Result<u8, PaintError> {
    u8::from_str_radix(s, 16).map_err(|_| PaintError::InvalidColor(raw.to_string()))
}

fn parse_hex_nibble(s: &str, raw: &str) -> Result<u8, PaintError> {
    u8::from_str_radix(s, 16).map_err(|_| PaintError::InvalidColor(raw.to_string()))
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ColorRole {
    Accent,
    Cover,
    CoverMuted,
    Background,
    Surface,
    Text,
    TextMuted,
    Border,
    Named(String),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ColorRef {
    Solid(Color),
    Role(ColorRole),
    RoleAlpha(ColorRole, f32),
}

impl ColorRef {
    pub fn hex(s: &str) -> Result<Self, PaintError> {
        Ok(Self::Solid(Color::from_hex(s)?))
    }

    pub fn role(role: ColorRole) -> Self {
        Self::Role(role)
    }

    pub fn role_alpha(role: ColorRole, alpha: f32) -> Self {
        Self::RoleAlpha(role, alpha)
    }

    pub fn resolve(&self, resolver: &dyn ColorResolver) -> Color {
        match self {
            Self::Solid(c) => *c,
            Self::Role(r) => resolver.resolve(r),
            Self::RoleAlpha(r, alpha) => resolver.resolve(r).with_alpha(*alpha),
        }
    }
}

impl From<Color> for ColorRef {
    fn from(value: Color) -> Self {
        Self::Solid(value)
    }
}

pub trait ColorResolver {
    fn resolve(&self, role: &ColorRole) -> Color;
}

#[derive(Debug, Clone)]
pub struct Palette {
    pub accent: Color,
    pub cover: Color,
    pub cover_muted: Color,
    pub background: Color,
    pub surface: Color,
    pub text: Color,
    pub text_muted: Color,
    pub border: Color,
    pub named: HashMap<String, Color>,
}

impl Default for Palette {
    fn default() -> Self {
        Self {
            accent: Color::rgb(255, 85, 0),
            cover: Color::rgb(235, 64, 52),
            cover_muted: Color::rgb(64, 38, 42),
            background: Color::rgba(20, 20, 24, 230),
            surface: Color::rgba(32, 32, 38, 220),
            text: Color::rgb(245, 245, 247),
            text_muted: Color::rgba(255, 255, 255, 148),
            border: Color::rgba(255, 255, 255, 30),
            named: HashMap::new(),
        }
    }
}

impl Palette {
    pub fn with_named(mut self, name: impl Into<String>, color: Color) -> Self {
        self.named.insert(name.into(), color);
        self
    }
}

impl ColorResolver for Palette {
    fn resolve(&self, role: &ColorRole) -> Color {
        match role {
            ColorRole::Accent => self.accent,
            ColorRole::Cover => self.cover,
            ColorRole::CoverMuted => self.cover_muted,
            ColorRole::Background => self.background,
            ColorRole::Surface => self.surface,
            ColorRole::Text => self.text,
            ColorRole::TextMuted => self.text_muted,
            ColorRole::Border => self.border,
            ColorRole::Named(name) => self.named.get(name).copied().unwrap_or(self.accent),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GradientStop {
    pub offset: f32,
    pub color: ColorRef,
}

impl GradientStop {
    pub fn new(offset: f32, color: impl Into<ColorRef>) -> Self {
        Self {
            offset: offset.clamp(0.0, 1.0),
            color: color.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LinearGradient {
    pub start: Point,
    pub end: Point,
    pub stops: Vec<GradientStop>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RadialGradient {
    pub center: Point,
    pub radius: f32,
    pub focal: Option<Point>,
    pub stops: Vec<GradientStop>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum ImageFit {
    #[default]
    Cover,
    Contain,
    Fill,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ImageFill {
    pub key: String,
    pub fit: ImageFit,
    pub opacity: f32,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub enum Paint {
    #[default]
    None,
    Solid(ColorRef),
    LinearGradient(LinearGradient),
    RadialGradient(RadialGradient),
    Image(ImageFill),
}

impl Paint {
    pub fn solid(color: impl Into<ColorRef>) -> Self {
        Self::Solid(color.into())
    }
}
