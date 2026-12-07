use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tao::dpi::{PhysicalPosition, PhysicalSize};
use tao::monitor::MonitorHandle;
use tao::window::{Window, WindowBuilder};

use crate::config::{MAIN_MIN_HEIGHT, MAIN_MIN_WIDTH, WINDOW_STATE_FILE};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct WindowBounds {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub maximized: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MonitorRect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

impl WindowBounds {
    pub fn load(path: &Path) -> Option<Self> {
        let raw = fs::read_to_string(path).ok()?;
        let parsed: Self = serde_json::from_str(&raw).ok()?;
        (parsed.width >= MAIN_MIN_WIDTH as u32 && parsed.height >= MAIN_MIN_HEIGHT as u32)
            .then_some(parsed)
    }

    pub fn save(&self, path: &Path) {
        let Ok(bytes) = serde_json::to_vec(self) else {
            return;
        };
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let tmp = path.with_extension("json.tmp");
        if fs::write(&tmp, bytes).is_ok() {
            let _ = fs::rename(&tmp, path);
        }
    }

    pub fn visible_on(&self, monitors: &[MonitorRect]) -> bool {
        if monitors.is_empty() {
            return true;
        }
        let right = i64::from(self.x) + i64::from(self.width);
        let bottom = i64::from(self.y) + i64::from(self.height);
        monitors.iter().any(|m| {
            let m_right = i64::from(m.x) + i64::from(m.width);
            let m_bottom = i64::from(m.y) + i64::from(m.height);
            let overlap_x = right.min(m_right) - i64::from(self.x).max(i64::from(m.x));
            let overlap_y = bottom.min(m_bottom) - i64::from(self.y).max(i64::from(m.y));
            overlap_x >= 100 && overlap_y >= 100
        })
    }
}

pub struct BoundsTracker {
    current: Option<WindowBounds>,
    path: PathBuf,
}

impl BoundsTracker {
    pub fn load(data_dir: &Path) -> Self {
        let path = data_dir.join(WINDOW_STATE_FILE);
        let current = WindowBounds::load(&path);
        Self { current, path }
    }

    pub fn apply_to_builder(&self, mut builder: WindowBuilder) -> WindowBuilder {
        if let Some(saved) = self.current {
            builder = builder.with_inner_size(PhysicalSize::new(saved.width, saved.height));
            if saved.maximized {
                builder = builder.with_maximized(true);
            }
        }
        builder
    }

    pub fn restore_position(&self, window: &Window) {
        let Some(saved) = self.current else {
            return;
        };
        let monitors = monitor_rects(window.available_monitors());
        if saved.visible_on(&monitors) {
            window.set_outer_position(PhysicalPosition::new(saved.x, saved.y));
        }
    }

    pub fn record(&mut self, window: &Window) {
        if !window.is_visible() || window.is_minimized() || window.fullscreen().is_some() {
            return;
        }
        if window.is_maximized() {
            if let Some(prev) = &mut self.current {
                prev.maximized = true;
            }
            return;
        }
        let size = window.inner_size();
        if size.width < MAIN_MIN_WIDTH as u32 || size.height < MAIN_MIN_HEIGHT as u32 {
            return;
        }
        let Ok(pos) = window.outer_position() else {
            return;
        };
        self.current = Some(WindowBounds {
            x: pos.x,
            y: pos.y,
            width: size.width,
            height: size.height,
            maximized: false,
        });
    }

    pub fn save(&self) {
        if let Some(bounds) = self.current {
            bounds.save(&self.path);
        }
    }
}

pub fn monitor_rects(monitors: impl Iterator<Item = MonitorHandle>) -> Vec<MonitorRect> {
    monitors
        .map(|m| {
            let pos = m.position();
            let size = m.size();
            MonitorRect {
                x: pos.x,
                y: pos.y,
                width: size.width,
                height: size.height,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saves_loads_and_validates_window_bounds() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(WINDOW_STATE_FILE);
        let bounds = WindowBounds {
            x: 120,
            y: 80,
            width: 1280,
            height: 820,
            maximized: false,
        };
        bounds.save(&path);
        assert_eq!(WindowBounds::load(&path), Some(bounds));

        let screen = [MonitorRect {
            x: 0,
            y: 0,
            width: 1920,
            height: 1080,
        }];
        assert!(bounds.visible_on(&screen));
        let offscreen = WindowBounds {
            x: 3000,
            y: 0,
            ..bounds
        };
        assert!(!offscreen.visible_on(&screen));
    }

    #[test]
    fn rejects_undersized_saved_bounds() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(WINDOW_STATE_FILE);
        let tiny = WindowBounds {
            x: 0,
            y: 0,
            width: 200,
            height: 200,
            maximized: false,
        };
        tiny.save(&path);
        assert_eq!(WindowBounds::load(&path), None);
    }
}
