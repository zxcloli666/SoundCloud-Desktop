use serde::{Deserialize, Serialize};
use tiny_skia::Transform;

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

impl Point {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0 };

    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct Size {
    pub width: f32,
    pub height: f32,
}

impl Size {
    pub const fn new(width: f32, height: f32) -> Self {
        Self { width, height }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Rect {
    pub const fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    pub fn from_ltrb(left: f32, top: f32, right: f32, bottom: f32) -> Self {
        Self {
            x: left,
            y: top,
            width: (right - left).max(0.0),
            height: (bottom - top).max(0.0),
        }
    }

    pub fn right(&self) -> f32 {
        self.x + self.width
    }

    pub fn bottom(&self) -> f32 {
        self.y + self.height
    }

    pub fn center(&self) -> Point {
        Point::new(self.x + self.width * 0.5, self.y + self.height * 0.5)
    }

    pub fn is_empty(&self) -> bool {
        self.width <= 0.0 || self.height <= 0.0
    }

    pub fn contains(&self, pt: Point) -> bool {
        pt.x >= self.x && pt.x <= self.right() && pt.y >= self.y && pt.y <= self.bottom()
    }

    pub fn inflate(&self, dx: f32, dy: f32) -> Self {
        Self::new(
            self.x - dx,
            self.y - dy,
            (self.width + dx * 2.0).max(0.0),
            (self.height + dy * 2.0).max(0.0),
        )
    }

    pub fn union(&self, other: Self) -> Self {
        if self.is_empty() {
            return other;
        }
        if other.is_empty() {
            return *self;
        }
        Self::from_ltrb(
            self.x.min(other.x),
            self.y.min(other.y),
            self.right().max(other.right()),
            self.bottom().max(other.bottom()),
        )
    }

    pub fn intersect(&self, other: Self) -> Option<Self> {
        let left = self.x.max(other.x);
        let top = self.y.max(other.y);
        let right = self.right().min(other.right());
        let bottom = self.bottom().min(other.bottom());
        if right > left && bottom > top {
            Some(Self::from_ltrb(left, top, right, bottom))
        } else {
            None
        }
    }

    pub fn scale(&self, factor: f32) -> Self {
        Self::new(
            self.x * factor,
            self.y * factor,
            self.width * factor,
            self.height * factor,
        )
    }

    pub fn transform_bounds(&self, tf: Transform) -> Self {
        let mut pts = [
            tiny_skia::Point::from_xy(self.x, self.y),
            tiny_skia::Point::from_xy(self.right(), self.y),
            tiny_skia::Point::from_xy(self.right(), self.bottom()),
            tiny_skia::Point::from_xy(self.x, self.bottom()),
        ];
        tf.map_points(&mut pts);
        let (mut min_x, mut min_y) = (f32::INFINITY, f32::INFINITY);
        let (mut max_x, mut max_y) = (f32::NEG_INFINITY, f32::NEG_INFINITY);
        for p in pts {
            min_x = min_x.min(p.x);
            min_y = min_y.min(p.y);
            max_x = max_x.max(p.x);
            max_y = max_y.max(p.y);
        }
        Self::from_ltrb(min_x, min_y, max_x, max_y)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct CornerRadii {
    pub top_left: f32,
    pub top_right: f32,
    pub bottom_right: f32,
    pub bottom_left: f32,
}

impl CornerRadii {
    pub const ZERO: Self = Self {
        top_left: 0.0,
        top_right: 0.0,
        bottom_right: 0.0,
        bottom_left: 0.0,
    };

    pub const fn uniform(radius: f32) -> Self {
        Self {
            top_left: radius,
            top_right: radius,
            bottom_right: radius,
            bottom_left: radius,
        }
    }

    pub const fn per_corner(tl: f32, tr: f32, br: f32, bl: f32) -> Self {
        Self {
            top_left: tl,
            top_right: tr,
            bottom_right: br,
            bottom_left: bl,
        }
    }

    pub fn is_zero(&self) -> bool {
        self.top_left <= 0.0
            && self.top_right <= 0.0
            && self.bottom_right <= 0.0
            && self.bottom_left <= 0.0
    }

    pub fn clamped(&self, width: f32, height: f32) -> Self {
        let (tl, tr, br, bl) = (
            self.top_left.max(0.0),
            self.top_right.max(0.0),
            self.bottom_right.max(0.0),
            self.bottom_left.max(0.0),
        );
        let top = if tl + tr > width && tl + tr > 0.0 {
            width / (tl + tr)
        } else {
            1.0
        };
        let bot = if bl + br > width && bl + br > 0.0 {
            width / (bl + br)
        } else {
            1.0
        };
        let left = if tl + bl > height && tl + bl > 0.0 {
            height / (tl + bl)
        } else {
            1.0
        };
        let right = if tr + br > height && tr + br > 0.0 {
            height / (tr + br)
        } else {
            1.0
        };
        let k = top.min(bot).min(left).min(right);
        Self {
            top_left: tl * k,
            top_right: tr * k,
            bottom_right: br * k,
            bottom_left: bl * k,
        }
    }

    pub fn contains_in_rect(&self, rect: Rect, pt: Point) -> bool {
        if !rect.contains(pt) {
            return false;
        }
        let r = self.clamped(rect.width, rect.height);
        let checks = [
            (
                rect.x + r.top_left,
                rect.y + r.top_left,
                r.top_left,
                true,
                true,
            ),
            (
                rect.right() - r.top_right,
                rect.y + r.top_right,
                r.top_right,
                false,
                true,
            ),
            (
                rect.right() - r.bottom_right,
                rect.bottom() - r.bottom_right,
                r.bottom_right,
                false,
                false,
            ),
            (
                rect.x + r.bottom_left,
                rect.bottom() - r.bottom_left,
                r.bottom_left,
                true,
                false,
            ),
        ];
        for (cx, cy, radius, is_left, is_top) in checks {
            if radius <= 0.0 {
                continue;
            }
            let in_x = if is_left { pt.x < cx } else { pt.x > cx };
            let in_y = if is_top { pt.y < cy } else { pt.y > cy };
            if in_x && in_y {
                let dx = pt.x - cx;
                let dy = pt.y - cy;
                if dx * dx + dy * dy > radius * radius {
                    return false;
                }
            }
        }
        true
    }
}

pub use crate::transform::Transform2D;
