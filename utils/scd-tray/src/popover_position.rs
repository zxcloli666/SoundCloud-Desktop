use serde::{Deserialize, Serialize};

use crate::action::TrayAnchor;

pub const POPOVER_GAP: f64 = 10.0;
pub const POPOVER_MARGIN: f64 = 8.0;
pub const MINI_PLAYER_FILE: &str = "mini_player.json";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Screen {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub scale: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PopoverSpec {
    pub size: (f64, f64),
    pub gap: f64,
    pub margin: f64,
}

pub fn fit(point: Point, size: (f64, f64), screens: &[Screen]) -> Option<Point> {
    screens.iter().find_map(|screen| {
        let (w, h) = (size.0 * screen.scale, size.1 * screen.scale);
        let cx = point.x as f64 + w / 2.0;
        let cy = point.y as f64 + h / 2.0;
        let inside = cx >= screen.x
            && cx < screen.x + screen.width
            && cy >= screen.y
            && cy < screen.y + screen.height;
        inside.then(|| Point {
            x: clamp(point.x as f64, screen.x, screen.x + screen.width - w) as i32,
            y: clamp(point.y as f64, screen.y, screen.y + screen.height - h) as i32,
        })
    })
}

pub fn anchor_point(anchor: &TrayAnchor) -> Option<(f64, f64)> {
    if let (Some(x), Some(y)) = (anchor.cursor_x, anchor.cursor_y) {
        return Some((x, y));
    }
    anchor.rect.map(|rect| {
        (
            rect.x + f64::from(rect.width) / 2.0,
            rect.y + f64::from(rect.height) / 2.0,
        )
    })
}

pub fn anchored(
    anchor: &TrayAnchor,
    spec: PopoverSpec,
    screens: &[Screen],
    primary_index: Option<usize>,
) -> Option<Point> {
    let cursor = anchor_point(anchor);
    let monitor = pick_screen(screens, primary_index, cursor)?;
    let (mx, my, mw, mh, scale) = (
        monitor.x,
        monitor.y,
        monitor.width,
        monitor.height,
        monitor.scale,
    );
    let (pw, ph, gap, margin) = (
        spec.size.0 * scale,
        spec.size.1 * scale,
        spec.gap * scale,
        spec.margin * scale,
    );
    let (ax, ay) = cursor.unwrap_or((mx + mw - pw / 2.0 - margin, my + mh - margin));
    let y = if ay < my + mh / 2.0 {
        ay + gap
    } else {
        ay - ph - gap
    };
    let x = clamp(ax - pw / 2.0, mx + margin, mx + mw - pw - margin);
    let y = clamp(y, my + margin, my + mh - ph - margin);
    Some(Point {
        x: x as i32,
        y: y as i32,
    })
}

fn pick_screen(
    screens: &[Screen],
    primary_index: Option<usize>,
    cursor: Option<(f64, f64)>,
) -> Option<&Screen> {
    if let Some((cx, cy)) = cursor
        && let Some(found) = screens.iter().find(|screen| {
            cx >= screen.x
                && cx < screen.x + screen.width
                && cy >= screen.y
                && cy < screen.y + screen.height
        })
    {
        return Some(found);
    }
    primary_index
        .and_then(|index| screens.get(index))
        .or_else(|| screens.first())
}

fn clamp(value: f64, min: f64, max: f64) -> f64 {
    value.min(max).max(min)
}
