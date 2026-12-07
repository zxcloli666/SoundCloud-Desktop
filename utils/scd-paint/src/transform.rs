use serde::{Deserialize, Serialize};
use tiny_skia::Transform;

use crate::geom::Point;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Transform2D {
    pub translate_x: f32,
    pub translate_y: f32,
    pub scale_x: f32,
    pub scale_y: f32,
    pub rotate_deg: f32,
    pub origin: Option<Point>,
}

impl Default for Transform2D {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl Transform2D {
    pub const IDENTITY: Self = Self {
        translate_x: 0.0,
        translate_y: 0.0,
        scale_x: 1.0,
        scale_y: 1.0,
        rotate_deg: 0.0,
        origin: None,
    };

    pub fn is_identity(&self) -> bool {
        self.translate_x == 0.0
            && self.translate_y == 0.0
            && self.scale_x == 1.0
            && self.scale_y == 1.0
            && self.rotate_deg == 0.0
    }

    pub fn to_skia(&self, default_origin: Point) -> Transform {
        if self.is_identity() {
            return Transform::identity();
        }
        let o = self.origin.unwrap_or(default_origin);
        Transform::from_translate(self.translate_x + o.x, self.translate_y + o.y)
            .pre_rotate(self.rotate_deg)
            .pre_scale(self.scale_x, self.scale_y)
            .pre_translate(-o.x, -o.y)
    }
}
