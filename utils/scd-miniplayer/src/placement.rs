use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use scd_tray::{
    MINI_PLAYER_FILE, POPOVER_GAP, POPOVER_MARGIN, Point, PopoverSpec, Screen, TrayAnchor,
    anchored, fit,
};
use serde::{Deserialize, Serialize};

use crate::model::MiniPlayerMode;

const PLACEMENT_TOLERANCE: i32 = 2;

static TMP_SEQ: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, PartialEq)]
pub struct MonitorRect {
    pub id: String,
    pub screen: Screen,
    pub is_primary: bool,
}

impl MonitorRect {
    pub fn from_screen(id: impl Into<String>, screen: Screen, is_primary: bool) -> Self {
        Self {
            id: id.into(),
            screen,
            is_primary,
        }
    }

    pub fn from_surface(monitors: &[scd_surface::MonitorInfo]) -> Vec<Self> {
        monitors
            .iter()
            .enumerate()
            .map(|(idx, m)| {
                let id = match &m.name {
                    Some(name) if !name.trim().is_empty() => {
                        format!("{name}:{}x{}", m.width, m.height)
                    }
                    _ => format!("display-{idx}:{},{}x{}", m.x, m.y, m.width),
                };
                Self {
                    id,
                    screen: Screen {
                        x: f64::from(m.x),
                        y: f64::from(m.y),
                        width: f64::from(m.width),
                        height: f64::from(m.height),
                        scale: m.scale_factor.max(1.0),
                    },
                    is_primary: m.is_primary,
                }
            })
            .collect()
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct StoredPositions {
    #[serde(default)]
    normal: BTreeMap<String, Point>,
    #[serde(default)]
    game: BTreeMap<String, Point>,
    #[serde(default)]
    last_monitor_normal: Option<String>,
    #[serde(default)]
    last_monitor_game: Option<String>,
}

#[derive(Default)]
pub struct PositionStore {
    path: Option<PathBuf>,
    data: StoredPositions,
    placed: Option<Point>,
    placed_mode: Option<MiniPlayerMode>,
    dirty: bool,
}

impl PositionStore {
    pub fn load(data_dir: &Path) -> Self {
        let path = data_dir.join(MINI_PLAYER_FILE);
        let data = fs::read(&path)
            .ok()
            .and_then(|bytes| parse_stored(&bytes))
            .unwrap_or_default();
        Self {
            path: Some(path),
            data,
            placed: None,
            placed_mode: None,
            dirty: false,
        }
    }

    pub fn place_for_show(
        &mut self,
        mode: MiniPlayerMode,
        size: (f64, f64),
        anchor: &TrayAnchor,
        monitors: &[MonitorRect],
    ) -> Option<Point> {
        let screens: Vec<Screen> = monitors.iter().map(|m| m.screen).collect();
        let primary = monitors.iter().position(|m| m.is_primary);
        let chosen = self
            .saved_for_mode(mode, monitors)
            .or(self.placed.filter(|_| self.placed_mode != Some(mode)))
            .and_then(|pt| fit_or_pull_back(pt, size, &screens, primary))
            .or_else(|| {
                let spec = PopoverSpec {
                    size,
                    gap: POPOVER_GAP,
                    margin: POPOVER_MARGIN,
                };
                anchored(anchor, spec, &screens, primary)
            })?;
        self.placed_mode = Some(mode);
        self.placed = Some(chosen);
        Some(chosen)
    }

    pub fn record_move(&mut self, mode: MiniPlayerMode, point: Point, monitors: &[MonitorRect]) {
        if self.placed.is_some_and(|p| near(p, point)) {
            return;
        }
        self.placed_mode = Some(mode);
        let monitor_id = monitor_id_for_point(point, monitors);
        let (map, last_slot) = self.mode_slots_mut(mode);
        let unchanged = map.get(&monitor_id) == Some(&point)
            && last_slot.as_deref() == Some(monitor_id.as_str());
        if unchanged {
            self.placed = Some(point);
            return;
        }
        map.insert(monitor_id.clone(), point);
        *last_slot = Some(monitor_id);
        self.placed = Some(point);
        self.dirty = true;
    }

    pub fn pull_back_on_monitor_change(
        &mut self,
        current: Point,
        size: (f64, f64),
        monitors: &[MonitorRect],
    ) -> Option<Point> {
        let screens: Vec<Screen> = monitors.iter().map(|m| m.screen).collect();
        let primary = monitors.iter().position(|m| m.is_primary);
        let adjusted = fit_or_pull_back(current, size, &screens, primary)?;
        if adjusted != current {
            self.placed = Some(adjusted);
            Some(adjusted)
        } else {
            None
        }
    }

    pub fn persist(&mut self) {
        if !self.dirty {
            return;
        }
        let Some(path) = &self.path else {
            return;
        };
        let Ok(bytes) = serde_json::to_vec_pretty(&self.data) else {
            return;
        };
        self.dirty = false;
        if let Err(error) = write_atomic(path, &bytes) {
            tracing::warn!(%error, path = %path.display(), "failed to persist mini_player.json");
        }
    }

    fn saved_for_mode(&self, mode: MiniPlayerMode, monitors: &[MonitorRect]) -> Option<Point> {
        let (map, last_slot) = match mode {
            MiniPlayerMode::Normal => (&self.data.normal, &self.data.last_monitor_normal),
            MiniPlayerMode::Game => (&self.data.game, &self.data.last_monitor_game),
        };
        if let Some(last_id) = last_slot
            && monitors.iter().any(|m| &m.id == last_id)
            && let Some(&pt) = map.get(last_id)
        {
            return Some(pt);
        }
        for mon in monitors {
            if let Some(&pt) = map.get(&mon.id) {
                return Some(pt);
            }
        }
        if let Some(last_id) = last_slot
            && let Some(&pt) = map.get(last_id)
        {
            return Some(pt);
        }
        map.values().next().copied()
    }

    fn mode_slots_mut(
        &mut self,
        mode: MiniPlayerMode,
    ) -> (&mut BTreeMap<String, Point>, &mut Option<String>) {
        match mode {
            MiniPlayerMode::Normal => (&mut self.data.normal, &mut self.data.last_monitor_normal),
            MiniPlayerMode::Game => (&mut self.data.game, &mut self.data.last_monitor_game),
        }
    }
}

pub fn fit_or_pull_back(
    point: Point,
    size: (f64, f64),
    screens: &[Screen],
    primary: Option<usize>,
) -> Option<Point> {
    if let Some(fitted) = fit(point, size, screens) {
        return Some(fitted);
    }
    let fallback = primary
        .and_then(|idx| screens.get(idx))
        .or_else(|| screens.first())?;
    let w = size.0 * fallback.scale;
    let h = size.1 * fallback.scale;
    let margin = POPOVER_MARGIN * fallback.scale;
    let max_x = (fallback.x + fallback.width - w - margin).max(fallback.x);
    let min_x = (fallback.x + margin).min(max_x);
    let max_y = (fallback.y + fallback.height - h - margin).max(fallback.y);
    let min_y = (fallback.y + margin).min(max_y);
    Some(Point {
        x: (f64::from(point.x)).clamp(min_x, max_x).round() as i32,
        y: (f64::from(point.y)).clamp(min_y, max_y).round() as i32,
    })
}

fn monitor_id_for_point(point: Point, monitors: &[MonitorRect]) -> String {
    let px = f64::from(point.x);
    let py = f64::from(point.y);
    if let Some(found) = monitors.iter().find(|m| {
        px >= m.screen.x
            && px < m.screen.x + m.screen.width
            && py >= m.screen.y
            && py < m.screen.y + m.screen.height
    }) {
        return found.id.clone();
    }
    monitors
        .iter()
        .find(|m| m.is_primary)
        .or_else(|| monitors.first())
        .map(|m| m.id.clone())
        .unwrap_or_else(|| "default".to_owned())
}

fn parse_stored(bytes: &[u8]) -> Option<StoredPositions> {
    if let Ok(parsed) = serde_json::from_slice::<StoredPositions>(bytes)
        && (!parsed.normal.is_empty() || !parsed.game.is_empty())
    {
        return Some(parsed);
    }
    let legacy = serde_json::from_slice::<Point>(bytes).ok()?;
    let mut normal = BTreeMap::new();
    normal.insert("legacy".to_owned(), legacy);
    Some(StoredPositions {
        normal,
        game: BTreeMap::new(),
        last_monitor_normal: Some("legacy".to_owned()),
        last_monitor_game: None,
    })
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
