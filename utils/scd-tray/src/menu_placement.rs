use std::time::{Duration, Instant};

use crate::action::TrayAnchor;
use crate::popover::Point;

pub const TRAY_MENU_LABEL: &str = "tray-menu";
pub const TRAY_MENU_WIDTH_MACOS: f64 = 300.0;
pub const TRAY_MENU_WIDTH_WINDOWS: f64 = 320.0;
pub const TRAY_MENU_INITIAL_HEIGHT: f64 = 400.0;
pub const TRAY_MENU_MIN_HEIGHT: f64 = 120.0;
pub const TRAY_MENU_MAX_HEIGHT: f64 = 720.0;
pub const TRAY_MENU_GAP_WINDOWS: f64 = 12.0;
pub const TRAY_MENU_GAP_MACOS: f64 = 6.0;
pub const TRAY_MENU_MARGIN: f64 = 8.0;

pub const MACOS_REOPEN_GUARD: Duration = Duration::from_millis(150);
pub const WINDOWS_SETTLE: Duration = Duration::from_millis(180);
pub const WINDOWS_REOPEN_GUARD: Duration = Duration::from_millis(250);

pub const fn tray_menu_width() -> f64 {
    if cfg!(target_os = "macos") {
        TRAY_MENU_WIDTH_MACOS
    } else {
        TRAY_MENU_WIDTH_WINDOWS
    }
}

pub fn clamp_menu_height(height: f64) -> f64 {
    height.clamp(TRAY_MENU_MIN_HEIGHT, TRAY_MENU_MAX_HEIGHT)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorkArea {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl WorkArea {
    pub fn right(self) -> f64 {
        self.x + self.width
    }

    pub fn bottom(self) -> f64 {
        self.y + self.height
    }

    pub fn contains(self, x: f64, y: f64) -> bool {
        x >= self.x && x < self.right() && y >= self.y && y < self.bottom()
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MonitorBounds {
    pub monitor: WorkArea,
    pub work: WorkArea,
    pub scale: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskbarEdge {
    Bottom,
    Top,
    Left,
    Right,
}

pub fn detect_taskbar_edge(anchor: &TrayAnchor, bounds: MonitorBounds) -> TaskbarEdge {
    let bottom_gap = bounds.monitor.bottom() - bounds.work.bottom();
    let top_gap = bounds.work.y - bounds.monitor.y;
    let left_gap = bounds.work.x - bounds.monitor.x;
    let right_gap = bounds.monitor.right() - bounds.work.right();
    let max_gap = bottom_gap.max(top_gap).max(left_gap).max(right_gap);
    if max_gap > 1.0 {
        if bottom_gap >= top_gap && bottom_gap >= left_gap && bottom_gap >= right_gap {
            return TaskbarEdge::Bottom;
        }
        if top_gap >= left_gap && top_gap >= right_gap {
            return TaskbarEdge::Top;
        }
        if left_gap >= right_gap {
            return TaskbarEdge::Left;
        }
        return TaskbarEdge::Right;
    }
    let Some((ax, ay)) = anchor_center(anchor) else {
        return TaskbarEdge::Bottom;
    };
    let d_bottom = (bounds.work.bottom() - ay).abs();
    let d_top = (ay - bounds.work.y).abs();
    let d_left = (ax - bounds.work.x).abs();
    let d_right = (bounds.work.right() - ax).abs();
    let min_d = d_bottom.min(d_top).min(d_left).min(d_right);
    if min_d == d_top {
        TaskbarEdge::Top
    } else if min_d == d_left {
        TaskbarEdge::Left
    } else if min_d == d_right {
        TaskbarEdge::Right
    } else {
        TaskbarEdge::Bottom
    }
}

pub fn place_flyout(
    anchor: &TrayAnchor,
    size: (f64, f64),
    bounds: MonitorBounds,
    gap: f64,
    margin: f64,
) -> Point {
    let w = size.0 * bounds.scale;
    let h = size.1 * bounds.scale;
    let gap = gap * bounds.scale;
    let margin = margin * bounds.scale;
    let work = bounds.work;
    let edge = detect_taskbar_edge(anchor, bounds);
    let (ax, ay) =
        anchor_center(anchor).unwrap_or((work.right() - w / 2.0 - margin, work.bottom() - margin));

    let (raw_x, raw_y) = match edge {
        TaskbarEdge::Bottom => {
            let base_y = anchor
                .rect
                .map(|r| r.y.min(work.bottom()))
                .unwrap_or(work.bottom());
            (ax - w / 2.0, base_y - h - gap)
        }
        TaskbarEdge::Top => {
            let base_y = anchor
                .rect
                .map(|r| (r.y + f64::from(r.height)).max(work.y))
                .unwrap_or(work.y);
            (ax - w / 2.0, base_y + gap)
        }
        TaskbarEdge::Left => {
            let base_x = anchor
                .rect
                .map(|r| (r.x + f64::from(r.width)).max(work.x))
                .unwrap_or(work.x);
            (base_x + gap, ay - h / 2.0)
        }
        TaskbarEdge::Right => {
            let base_x = anchor
                .rect
                .map(|r| r.x.min(work.right()))
                .unwrap_or(work.right());
            (base_x - w - gap, ay - h / 2.0)
        }
    };

    clamp_to_work(raw_x, raw_y, w, h, work, margin)
}

pub fn place_under_status_item(
    anchor: &TrayAnchor,
    size: (f64, f64),
    work: WorkArea,
    gap: f64,
    margin: f64,
) -> Point {
    let (w, h) = size;
    let (raw_x, raw_y) = if let Some(rect) = anchor.rect {
        let cx = rect.x + f64::from(rect.width) / 2.0;
        let below = rect.y + f64::from(rect.height) + gap;
        (cx - w / 2.0, below.max(work.y + gap))
    } else if let (Some(cx), Some(cy)) = (anchor.cursor_x, anchor.cursor_y) {
        (cx - w / 2.0, (cy + gap).max(work.y + gap))
    } else {
        (work.right() - w - margin, work.y + gap)
    };
    clamp_to_work_xy(raw_x, raw_y, w, h, work, margin, gap.min(margin))
}

pub fn pick_monitor(monitors: &[MonitorBounds], anchor: &TrayAnchor) -> Option<MonitorBounds> {
    if let Some((cx, cy)) = anchor_center(anchor)
        && let Some(found) = monitors.iter().find(|m| m.monitor.contains(cx, cy))
    {
        return Some(*found);
    }
    monitors.first().copied()
}

pub fn anchor_center(anchor: &TrayAnchor) -> Option<(f64, f64)> {
    if let Some(rect) = anchor.rect {
        return Some((
            rect.x + f64::from(rect.width) / 2.0,
            rect.y + f64::from(rect.height) / 2.0,
        ));
    }
    match (anchor.cursor_x, anchor.cursor_y) {
        (Some(x), Some(y)) => Some((x, y)),
        _ => None,
    }
}

fn clamp_to_work(x: f64, y: f64, w: f64, h: f64, work: WorkArea, margin: f64) -> Point {
    clamp_to_work_xy(x, y, w, h, work, margin, margin)
}

fn clamp_to_work_xy(
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    work: WorkArea,
    margin_x: f64,
    margin_y: f64,
) -> Point {
    let min_x = work.x + margin_x;
    let max_x = (work.right() - w - margin_x).max(work.x);
    let min_y = work.y + margin_y;
    let max_y = (work.bottom() - h - margin_y).max(work.y);
    let cx = if min_x <= max_x {
        x.clamp(min_x, max_x)
    } else {
        work.x
    };
    let cy = if min_y <= max_y {
        y.clamp(min_y, max_y)
    } else {
        work.y
    };
    Point {
        x: cx.round() as i32,
        y: cy.round() as i32,
    }
}

#[derive(Debug, Clone)]
pub struct MenuGuard {
    settle: Duration,
    reopen_guard: Duration,
    visible: bool,
    opened_at: Option<Instant>,
    last_hide: Option<Instant>,
}

impl MenuGuard {
    pub fn new(settle: Duration, reopen_guard: Duration) -> Self {
        Self {
            settle,
            reopen_guard,
            visible: false,
            opened_at: None,
            last_hide: None,
        }
    }

    pub fn macos() -> Self {
        Self::new(Duration::ZERO, MACOS_REOPEN_GUARD)
    }

    pub fn windows() -> Self {
        Self::new(WINDOWS_SETTLE, WINDOWS_REOPEN_GUARD)
    }

    pub fn is_visible(&self) -> bool {
        self.visible
    }

    pub fn can_open(&self, now: Instant) -> bool {
        if self.visible {
            return false;
        }
        self.last_hide
            .is_none_or(|hidden| now.saturating_duration_since(hidden) >= self.reopen_guard)
    }

    pub fn should_dismiss_on_inactive(&self, now: Instant) -> bool {
        if !self.visible {
            return false;
        }
        self.opened_at
            .is_some_and(|opened| now.saturating_duration_since(opened) >= self.settle)
    }

    pub fn mark_opened(&mut self, now: Instant) {
        self.visible = true;
        self.opened_at = Some(now);
    }

    pub fn mark_hidden(&mut self, now: Instant) {
        self.visible = false;
        self.opened_at = None;
        self.last_hide = Some(now);
    }
}
