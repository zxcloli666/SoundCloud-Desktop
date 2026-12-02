use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::action::{PopoverTrigger, TrayAnchor};
pub use crate::popover_position::{PopoverSpec, Screen, anchor_point, anchored, fit};

pub const POPOVER_LABEL: &str = "tray-popover";
pub const POPOVER_W: f64 = 384.0;
pub const POPOVER_H: f64 = 248.0;
pub const POPOVER_GAP: f64 = 10.0;
pub const POPOVER_MARGIN: f64 = 8.0;
pub const PLACEMENT_TOLERANCE: i32 = 2;
pub const REOPEN_DEBOUNCE: Duration = Duration::from_millis(250);
pub const MINI_PLAYER_FILE: &str = "mini_player.json";

static TMP_SEQ: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToggleDecision {
    Show(Option<Point>),
    Hide,
    Debounced,
}

#[derive(Default)]
struct Slots {
    placed: Option<Point>,
    chosen: Option<Point>,
    dirty: bool,
}

#[derive(Default)]
pub struct PositionMemory {
    path: Option<PathBuf>,
    slots: Mutex<Slots>,
}

impl PositionMemory {
    pub fn load(data_dir: &Path) -> Self {
        let path = data_dir.join(MINI_PLAYER_FILE);
        let chosen = fs::read(&path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Point>(&bytes).ok());
        Self {
            path: Some(path),
            slots: Mutex::new(Slots {
                chosen,
                ..Slots::default()
            }),
        }
    }

    pub fn chosen(&self) -> Option<Point> {
        self.slots
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .chosen
    }

    pub fn mark_placed(&self, point: Point) {
        self.slots
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .placed = Some(point);
    }

    pub fn record_move(&self, point: Point) {
        let mut slots = self.slots.lock().unwrap_or_else(PoisonError::into_inner);
        if slots.placed.is_some_and(|placed| near(placed, point)) || slots.chosen == Some(point) {
            return;
        }
        slots.chosen = Some(point);
        slots.placed = Some(point);
        slots.dirty = true;
    }

    pub fn persist(&self) {
        let Some(path) = &self.path else {
            return;
        };
        let point = {
            let mut slots = self.slots.lock().unwrap_or_else(PoisonError::into_inner);
            if !slots.dirty {
                return;
            }
            slots.dirty = false;
            slots.chosen
        };
        let Some(point) = point else {
            return;
        };
        let Ok(bytes) = serde_json::to_vec(&point) else {
            return;
        };
        if let Err(error) = write_atomic(path, &bytes) {
            tracing::warn!(%error, path = %path.display(), "failed to persist mini_player.json");
        }
    }
}

#[derive(Default)]
pub struct PopoverState {
    position: PositionMemory,
    last_hide: Mutex<Option<Instant>>,
}

impl PopoverState {
    pub fn load(data_dir: Option<&Path>) -> Self {
        Self {
            position: data_dir.map(PositionMemory::load).unwrap_or_default(),
            last_hide: Mutex::new(None),
        }
    }

    pub fn decide_toggle(
        &self,
        visible: bool,
        anchor: &TrayAnchor,
        trigger: PopoverTrigger,
        screens: &[Screen],
        primary_index: Option<usize>,
    ) -> ToggleDecision {
        if visible {
            return ToggleDecision::Hide;
        }
        if trigger == PopoverTrigger::Click && self.recently_hidden() {
            return ToggleDecision::Debounced;
        }
        let point = self.place_for_show(anchor, screens, primary_index);
        ToggleDecision::Show(point)
    }

    pub fn place_for_show(
        &self,
        anchor: &TrayAnchor,
        screens: &[Screen],
        primary_index: Option<usize>,
    ) -> Option<Point> {
        let point = self
            .position
            .chosen()
            .and_then(|saved| fit(saved, PopoverSpec::MINI_PLAYER.size, screens))
            .or_else(|| anchored(anchor, PopoverSpec::MINI_PLAYER, screens, primary_index))?;
        self.position.mark_placed(point);
        Some(point)
    }

    pub fn mark_hidden(&self) {
        *self
            .last_hide
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Some(Instant::now());
        self.position.persist();
    }

    pub fn recently_hidden(&self) -> bool {
        self.last_hide
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .is_some_and(|at| at.elapsed() < REOPEN_DEBOUNCE)
    }

    pub fn record_move(&self, point: Point) {
        self.position.record_move(point);
    }

    pub fn persist(&self) {
        self.position.persist();
    }
}

fn near(a: Point, b: Point) -> bool {
    (a.x - b.x).abs() <= PLACEMENT_TOLERANCE && (a.y - b.y).abs() <= PLACEMENT_TOLERANCE
}

fn write_atomic(path: &Path, content: &[u8]) -> std::io::Result<()> {
    let parent = path
        .parent()
        .ok_or_else(|| std::io::Error::other("mini_player.json has no parent directory"))?;
    fs::create_dir_all(parent)?;
    let pid = std::process::id();
    let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp = parent.join(format!(".{MINI_PLAYER_FILE}.{pid}.{seq}.tmp"));
    let write_result = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&tmp)
        .and_then(|mut file| {
            file.write_all(content)?;
            file.flush()
        });
    if let Err(error) = write_result {
        let _ = fs::remove_file(&tmp);
        return Err(error);
    }
    if let Err(error) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(error);
    }
    Ok(())
}
