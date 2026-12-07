use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::anim::Animation;
use crate::color::{ColorRef, ImageFit, Paint};
use crate::geom::{CornerRadii, Point, Rect, Size};
use crate::path::PathData;
use crate::query::{collect_a11y, collect_deadline, hit_layer};
use crate::style::{Border, LayerStyle, StateOverride, StrokeStyle};
use crate::text::TextLayer;

pub const DEFAULT_FRAME_STEP: Duration = Duration::from_nanos(16_666_667);

#[derive(Debug, Clone, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub struct LayerId(pub String);

impl LayerId {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<&str> for LayerId {
    fn from(value: &str) -> Self {
        Self(value.to_string())
    }
}

impl From<String> for LayerId {
    fn from(value: String) -> Self {
        Self(value)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AccessibilityRole {
    Button,
    Slider,
    Toggle,
    Checkbox,
    MenuItem,
    Menu,
    Label,
    Image,
    Group,
    Dialog,
    Window,
    ProgressBar,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccessibilityInfo {
    pub role: AccessibilityRole,
    pub name: String,
    pub value: Option<String>,
    pub disabled: bool,
    pub checked: Option<bool>,
}

impl AccessibilityInfo {
    pub fn new(role: AccessibilityRole, name: impl Into<String>) -> Self {
        Self {
            role,
            name: name.into(),
            value: None,
            disabled: false,
            checked: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AccessibilityNode {
    pub id: LayerId,
    pub role: AccessibilityRole,
    pub name: String,
    pub value: Option<String>,
    pub bounds: Rect,
    pub disabled: bool,
    pub checked: Option<bool>,
    pub hovered: bool,
    pub pressed: bool,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct InteractionState {
    pub hovered: Option<LayerId>,
    pub pressed: Option<LayerId>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum LayerKind {
    Rect {
        rect: Rect,
        fill: Paint,
        border: Option<Border>,
    },
    RoundedRect {
        rect: Rect,
        radii: CornerRadii,
        fill: Paint,
        border: Option<Border>,
    },
    Ellipse {
        rect: Rect,
        fill: Paint,
        border: Option<Border>,
    },
    Path {
        path: PathData,
        fill: Paint,
        stroke: Option<StrokeStyle>,
    },
    Text(TextLayer),
    Image {
        rect: Rect,
        key: String,
        fit: ImageFit,
        radii: CornerRadii,
    },
    Svg {
        rect: Rect,
        key: String,
        tint: Option<ColorRef>,
        fit: ImageFit,
    },
    Group {
        bounds: Option<Rect>,
        children: Vec<Layer>,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Layer {
    pub id: LayerId,
    pub kind: LayerKind,
    pub style: LayerStyle,
    pub hover_style: Option<StateOverride>,
    pub pressed_style: Option<StateOverride>,
    pub animations: Vec<Animation>,
    pub interactive: bool,
    pub accessibility: Option<AccessibilityInfo>,
}

impl Layer {
    pub fn new(id: impl Into<LayerId>, kind: LayerKind) -> Self {
        Self {
            id: id.into(),
            kind,
            style: LayerStyle::default(),
            hover_style: None,
            pressed_style: None,
            animations: Vec::new(),
            interactive: false,
            accessibility: None,
        }
    }

    pub fn with_style(mut self, style: LayerStyle) -> Self {
        self.style = style;
        self
    }

    pub fn with_interactive(mut self, info: AccessibilityInfo) -> Self {
        self.interactive = true;
        self.accessibility = Some(info);
        self
    }

    pub fn local_bounds(&self) -> Rect {
        match &self.kind {
            LayerKind::Rect { rect, .. }
            | LayerKind::RoundedRect { rect, .. }
            | LayerKind::Ellipse { rect, .. }
            | LayerKind::Image { rect, .. }
            | LayerKind::Svg { rect, .. } => *rect,
            LayerKind::Text(t) => t.rect,
            LayerKind::Path { path, .. } => path.bounds(),
            LayerKind::Group { bounds, children } => bounds.unwrap_or_else(|| {
                children.iter().fold(Rect::default(), |acc, child| {
                    acc.union(child.local_bounds())
                })
            }),
        }
    }

    pub(crate) fn effective_transform(
        &self,
        now: Duration,
        state: &InteractionState,
    ) -> crate::geom::Transform2D {
        crate::resolve::resolve_transform(self, now, state)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Scene {
    pub size: Size,
    pub scale: f32,
    pub background: Option<ColorRef>,
    #[serde(default)]
    pub max_fps: Option<f32>,
    pub layers: Vec<Layer>,
}

impl Scene {
    pub fn new(width: f32, height: f32, scale: f32) -> Self {
        Self {
            size: Size::new(width, height),
            scale: scale.max(0.25),
            background: None,
            max_fps: None,
            layers: Vec::new(),
        }
    }

    pub fn with_max_fps(mut self, fps: f32) -> Self {
        self.max_fps = if fps.is_finite() && fps > 0.0 {
            Some(fps.clamp(1.0, 240.0))
        } else {
            None
        };
        self
    }

    pub fn frame_step(&self) -> Duration {
        match self.max_fps {
            Some(fps) if fps.is_finite() && fps > 0.0 => {
                Duration::from_secs_f64(1.0 / f64::from(fps.clamp(1.0, 240.0)))
            }
            _ => DEFAULT_FRAME_STEP,
        }
    }

    pub fn next_deadline(&self, now: Duration) -> Option<Duration> {
        self.next_deadline_with_step(now, self.frame_step())
    }

    pub fn next_deadline_with_step(&self, now: Duration, step: Duration) -> Option<Duration> {
        let mut earliest: Option<Duration> = None;
        for layer in &self.layers {
            collect_deadline(layer, now, step, &mut earliest);
        }
        earliest
    }

    pub fn hit_test(&self, pt: Point, now: Duration, state: &InteractionState) -> Option<LayerId> {
        let mut found = None;
        for layer in self.layers.iter().rev() {
            if hit_layer(
                layer,
                pt,
                tiny_skia::Transform::identity(),
                now,
                state,
                &mut found,
            ) {
                return found;
            }
        }
        None
    }

    pub fn accessibility_list(
        &self,
        now: Duration,
        state: &InteractionState,
    ) -> Vec<AccessibilityNode> {
        let mut out = Vec::new();
        for layer in &self.layers {
            collect_a11y(
                layer,
                tiny_skia::Transform::identity(),
                now,
                state,
                &mut out,
            );
        }
        out
    }
}
