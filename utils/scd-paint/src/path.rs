use serde::{Deserialize, Serialize};
use tiny_skia::{Path, PathBuilder};

use crate::geom::{CornerRadii, Point, Rect};

const KAPPA: f32 = 0.552_284_8;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum PathCommand {
    MoveTo(Point),
    LineTo(Point),
    QuadTo(Point, Point),
    CubicTo(Point, Point, Point),
    Close,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct PathData {
    pub commands: Vec<PathCommand>,
}

impl PathData {
    pub fn new() -> Self {
        Self {
            commands: Vec::new(),
        }
    }

    pub fn move_to(mut self, x: f32, y: f32) -> Self {
        self.commands.push(PathCommand::MoveTo(Point::new(x, y)));
        self
    }

    pub fn line_to(mut self, x: f32, y: f32) -> Self {
        self.commands.push(PathCommand::LineTo(Point::new(x, y)));
        self
    }

    pub fn quad_to(mut self, cx: f32, cy: f32, x: f32, y: f32) -> Self {
        self.commands
            .push(PathCommand::QuadTo(Point::new(cx, cy), Point::new(x, y)));
        self
    }

    pub fn cubic_to(mut self, c1x: f32, c1y: f32, c2x: f32, c2y: f32, x: f32, y: f32) -> Self {
        self.commands.push(PathCommand::CubicTo(
            Point::new(c1x, c1y),
            Point::new(c2x, c2y),
            Point::new(x, y),
        ));
        self
    }

    pub fn close(mut self) -> Self {
        self.commands.push(PathCommand::Close);
        self
    }

    pub fn to_skia_path(&self) -> Option<Path> {
        let mut pb = PathBuilder::new();
        for cmd in &self.commands {
            match *cmd {
                PathCommand::MoveTo(p) => pb.move_to(p.x, p.y),
                PathCommand::LineTo(p) => pb.line_to(p.x, p.y),
                PathCommand::QuadTo(c, p) => pb.quad_to(c.x, c.y, p.x, p.y),
                PathCommand::CubicTo(c1, c2, p) => pb.cubic_to(c1.x, c1.y, c2.x, c2.y, p.x, p.y),
                PathCommand::Close => pb.close(),
            }
        }
        pb.finish()
    }

    pub fn bounds(&self) -> Rect {
        self.to_skia_path()
            .map(|p| {
                let b = p.bounds();
                Rect::from_ltrb(b.left(), b.top(), b.right(), b.bottom())
            })
            .unwrap_or_default()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ClipShape {
    Rect(Rect),
    RoundedRect { rect: Rect, radii: CornerRadii },
    Path(PathData),
}

impl ClipShape {
    pub fn contains(&self, pt: Point) -> bool {
        match self {
            Self::Rect(r) => r.contains(pt),
            Self::RoundedRect { rect, radii } => radii.contains_in_rect(*rect, pt),
            Self::Path(path) => path.bounds().contains(pt),
        }
    }

    pub fn to_skia_path(&self) -> Option<Path> {
        match self {
            Self::Rect(r) => build_rect_path(*r),
            Self::RoundedRect { rect, radii } => build_rrect_path(*rect, *radii),
            Self::Path(path) => path.to_skia_path(),
        }
    }
}

pub fn build_rect_path(rect: Rect) -> Option<Path> {
    if rect.is_empty() {
        return None;
    }
    tiny_skia::Rect::from_xywh(rect.x, rect.y, rect.width, rect.height).map(PathBuilder::from_rect)
}

pub fn build_rrect_path(rect: Rect, radii: CornerRadii) -> Option<Path> {
    if rect.is_empty() {
        return None;
    }
    if radii.is_zero() {
        return build_rect_path(rect);
    }
    let r = radii.clamped(rect.width, rect.height);
    let (l, t, ri, b) = (rect.x, rect.y, rect.right(), rect.bottom());
    let mut pb = PathBuilder::new();
    pb.move_to(l + r.top_left, t);
    pb.line_to(ri - r.top_right, t);
    if r.top_right > 0.0 {
        let k = r.top_right * KAPPA;
        pb.cubic_to(
            ri - r.top_right + k,
            t,
            ri,
            t + r.top_right - k,
            ri,
            t + r.top_right,
        );
    }
    pb.line_to(ri, b - r.bottom_right);
    if r.bottom_right > 0.0 {
        let k = r.bottom_right * KAPPA;
        pb.cubic_to(
            ri,
            b - r.bottom_right + k,
            ri - r.bottom_right + k,
            b,
            ri - r.bottom_right,
            b,
        );
    }
    pb.line_to(l + r.bottom_left, b);
    if r.bottom_left > 0.0 {
        let k = r.bottom_left * KAPPA;
        pb.cubic_to(
            l + r.bottom_left - k,
            b,
            l,
            b - r.bottom_left + k,
            l,
            b - r.bottom_left,
        );
    }
    pb.line_to(l, t + r.top_left);
    if r.top_left > 0.0 {
        let k = r.top_left * KAPPA;
        pb.cubic_to(
            l,
            t + r.top_left - k,
            l + r.top_left - k,
            t,
            l + r.top_left,
            t,
        );
    }
    pb.close();
    pb.finish()
}

pub fn build_ellipse_path(rect: Rect) -> Option<Path> {
    if rect.is_empty() {
        return None;
    }
    tiny_skia::Rect::from_xywh(rect.x, rect.y, rect.width, rect.height)
        .and_then(PathBuilder::from_oval)
}
