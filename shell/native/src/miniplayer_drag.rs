use scd_miniplayer::{
    MiniPlayerGameLook, MiniPlayerMode, MonitorRect, PositionStore, ThemeWindowMetrics,
};
use scd_surface::{
    PointerButton, SurfaceEvent, SurfaceInput, SurfaceWindow, WindowMaterial, WindowMode,
};
use scd_tray::TrayAnchor;

use crate::miniplayer_metrics::{default_metrics, surface_material_for, surface_mode_for};

#[cfg(not(target_os = "windows"))]
use crate::miniplayer_metrics::{logical_to_physical, monitor_scale_at};

pub(crate) struct SurfaceTrack {
    pub mode: MiniPlayerMode,
    pub look: MiniPlayerGameLook,
    pub material: WindowMaterial,
    pub click_through: bool,
    pub metrics: ThemeWindowMetrics,
}

impl Default for SurfaceTrack {
    fn default() -> Self {
        Self {
            mode: MiniPlayerMode::Normal,
            look: MiniPlayerGameLook::Compact,
            material: surface_material_for(false, 1.0, None),
            click_through: false,
            metrics: default_metrics(MiniPlayerMode::Normal, MiniPlayerGameLook::Compact),
        }
    }
}

pub(crate) struct OverlayDrag {
    offset_x: f64,
    offset_y: f64,
    last_local: (f32, f32),
    win_pos: (f64, f64),
    use_cursor: bool,
    #[cfg_attr(target_os = "macos", allow(dead_code))]
    captured: bool,
}

impl OverlayDrag {
    fn from_positions(
        win_pos: (f64, f64),
        cursor: Option<(f64, f64)>,
        local: (f32, f32),
        captured: bool,
    ) -> Self {
        if let Some((cx, cy)) = cursor {
            Self {
                offset_x: cx - win_pos.0,
                offset_y: cy - win_pos.1,
                last_local: local,
                win_pos,
                use_cursor: true,
                captured,
            }
        } else {
            Self {
                offset_x: 0.0,
                offset_y: 0.0,
                last_local: local,
                win_pos,
                use_cursor: false,
                captured,
            }
        }
    }

    fn advance(&mut self, cursor: Option<(f64, f64)>, local: (f32, f32), scale: f64) -> (f64, f64) {
        let next = if self.use_cursor
            && let Some((cx, cy)) = cursor
        {
            (cx - self.offset_x, cy - self.offset_y)
        } else {
            let dx = f64::from(local.0 - self.last_local.0);
            let dy = f64::from(local.1 - self.last_local.1);
            self.last_local = local;
            (self.win_pos.0 + dx * scale, self.win_pos.1 + dy * scale)
        };
        self.win_pos = next;
        next
    }

    #[cfg_attr(target_os = "macos", allow(dead_code))]
    fn should_end_on_leave(&self, left_button_down: bool) -> bool {
        !self.captured && !left_button_down
    }
}

#[cfg(target_os = "windows")]
fn win_physical_cursor() -> Option<(f64, f64)> {
    use windows::Win32::Foundation::POINT;
    use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;
    let mut pt = POINT::default();
    unsafe { GetCursorPos(&mut pt) }
        .ok()
        .map(|()| (f64::from(pt.x), f64::from(pt.y)))
}

#[cfg(target_os = "windows")]
fn win_capture(surface: &SurfaceWindow) -> bool {
    use tao::platform::windows::WindowExtWindows;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::Input::KeyboardAndMouse::SetCapture;
    let hwnd = HWND(surface.window().hwnd() as *mut _);
    unsafe {
        SetCapture(hwnd);
    }
    true
}

#[cfg(target_os = "windows")]
fn win_release_capture() {
    use windows::Win32::UI::Input::KeyboardAndMouse::ReleaseCapture;
    let _ = unsafe { ReleaseCapture() };
}

#[cfg(target_os = "windows")]
fn win_left_button_down() -> bool {
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON};
    unsafe { (GetAsyncKeyState(i32::from(VK_LBUTTON.0)) as u16) & 0x8000 != 0 }
}

fn drag_win_pos(surface: &SurfaceWindow) -> (f64, f64) {
    #[cfg(target_os = "windows")]
    {
        surface
            .window()
            .outer_position()
            .map(|p| (f64::from(p.x), f64::from(p.y)))
            .unwrap_or((0.0, 0.0))
    }
    #[cfg(not(target_os = "windows"))]
    {
        surface.outer_position().unwrap_or((0.0, 0.0))
    }
}

fn drag_cursor_pos(surface: &SurfaceWindow) -> Option<(f64, f64)> {
    #[cfg(target_os = "windows")]
    {
        let _ = surface;
        win_physical_cursor()
    }
    #[cfg(not(target_os = "windows"))]
    {
        surface.cursor_position()
    }
}

fn drag_scale(surface: &SurfaceWindow) -> f64 {
    if cfg!(target_os = "windows") {
        surface.scale_factor().max(1.0)
    } else {
        1.0
    }
}

fn set_drag_pos(surface: &mut SurfaceWindow, x: f64, y: f64) {
    #[cfg(target_os = "windows")]
    surface
        .window()
        .set_outer_position(tao::dpi::PhysicalPosition::new(
            x.round() as i32,
            y.round() as i32,
        ));
    #[cfg(not(target_os = "windows"))]
    surface.set_position(x, y);
}

pub(crate) fn begin_drag(surface: &SurfaceWindow, event: &SurfaceEvent) -> Option<OverlayDrag> {
    if surface.click_through() {
        return None;
    }
    if !surface.uses_manual_drag() {
        let _ = surface.window().drag_window();
        return None;
    }
    let local = match event {
        SurfaceEvent::Input(SurfaceInput::PointerDown { x, y, .. }) => (*x, *y),
        _ => (0.0, 0.0),
    };
    let win_pos = drag_win_pos(surface);
    let cursor = drag_cursor_pos(surface);
    #[cfg(target_os = "windows")]
    let captured = win_capture(surface);
    #[cfg(not(target_os = "windows"))]
    let captured = false;
    Some(OverlayDrag::from_positions(
        win_pos, cursor, local, captured,
    ))
}

pub(crate) fn step_overlay_drag(
    drag_slot: &mut Option<OverlayDrag>,
    surface: &mut SurfaceWindow,
    event: &SurfaceEvent,
    positions: &mut PositionStore,
    mode: MiniPlayerMode,
) -> bool {
    let Some(drag) = drag_slot.as_mut() else {
        return false;
    };
    match event {
        SurfaceEvent::Input(SurfaceInput::PointerMove { x, y }) => {
            let scale = drag_scale(surface);
            let cursor = drag_cursor_pos(surface);
            let (nx, ny) = drag.advance(cursor, (*x, *y), scale);
            set_drag_pos(surface, nx, ny);
            true
        }
        SurfaceEvent::Input(SurfaceInput::PointerUp {
            button: PointerButton::Left,
            ..
        }) => {
            #[cfg(target_os = "windows")]
            if drag.captured {
                win_release_capture();
            }
            *drag_slot = None;
            record_position(surface, positions, mode);
            positions.persist();
            true
        }
        #[cfg(not(target_os = "macos"))]
        SurfaceEvent::Input(SurfaceInput::PointerLeave) => {
            #[cfg(target_os = "windows")]
            let left_down = win_left_button_down();
            #[cfg(not(target_os = "windows"))]
            let left_down = false;
            if !drag.should_end_on_leave(left_down) {
                return true;
            }
            *drag_slot = None;
            record_position(surface, positions, mode);
            positions.persist();
            true
        }
        _ => false,
    }
}

pub(crate) fn record_position(
    surface: &SurfaceWindow,
    positions: &mut PositionStore,
    mode: MiniPlayerMode,
) {
    let monitors = MonitorRect::from_surface(&surface.monitors());
    #[cfg(target_os = "windows")]
    let pt = {
        let Ok(pos) = surface.window().outer_position() else {
            return;
        };
        scd_tray::Point { x: pos.x, y: pos.y }
    };
    #[cfg(not(target_os = "windows"))]
    let pt = {
        let Some((lx, ly)) = surface.outer_position() else {
            return;
        };
        logical_to_physical(lx, ly, &monitors, surface.scale_factor())
    };
    positions.record_move(mode, pt, &monitors);
}

pub(crate) fn place_window(
    surface: &mut SurfaceWindow,
    positions: &mut PositionStore,
    mode: MiniPlayerMode,
    metrics: ThemeWindowMetrics,
    anchor: &TrayAnchor,
) {
    let monitors = MonitorRect::from_surface(&surface.monitors());
    if let Some(pt) =
        positions.place_for_show(mode, (metrics.width, metrics.height), anchor, &monitors)
    {
        #[cfg(target_os = "windows")]
        surface
            .window()
            .set_outer_position(tao::dpi::PhysicalPosition::new(pt.x, pt.y));
        #[cfg(not(target_os = "windows"))]
        {
            let sc = monitor_scale_at(pt, &monitors, surface.scale_factor());
            surface.set_position(f64::from(pt.x) / sc, f64::from(pt.y) / sc);
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn sync_surface_props(
    surface: &mut SurfaceWindow,
    positions: &mut PositionStore,
    anchor: &TrayAnchor,
    track: &mut SurfaceTrack,
    mode: MiniPlayerMode,
    look: MiniPlayerGameLook,
    metrics: ThemeWindowMetrics,
    solid: bool,
    alpha: f32,
    click_through: bool,
    force_place: bool,
) -> bool {
    let mode_changed = mode != track.mode;
    let size_changed = mode_changed
        || look != track.look
        || (metrics.width - track.metrics.width).abs() > 0.25
        || (metrics.height - track.metrics.height).abs() > 0.25;
    let chrome_changed = size_changed
        || (metrics.corner_radius - track.metrics.corner_radius).abs() > 0.25
        || metrics.bleed != track.metrics.bleed;

    if mode_changed && !force_place {
        record_position(surface, positions, track.mode);
        positions.persist();
    }
    let next_mat = surface_material_for(solid, alpha, metrics.material);
    let material_changed = next_mat != track.material;
    if material_changed {
        let _ = surface.set_material(next_mat);
        track.material = next_mat;
    }
    if mode_changed {
        let target_mode = if mode == MiniPlayerMode::Game && !surface.capabilities().on_top_no_focus
        {
            WindowMode::Normal
        } else {
            surface_mode_for(mode)
        };
        let _ = surface.set_mode(target_mode);
        track.mode = mode;
    }
    if chrome_changed || force_place {
        if size_changed || force_place {
            surface.set_size(metrics.width, metrics.height);
        }
        surface.set_effect_insets(
            metrics.bleed[0],
            metrics.bleed[1],
            metrics.bleed[2],
            metrics.bleed[3],
        );
        surface.set_corner_radius(metrics.corner_radius);
        track.look = look;
        track.metrics = metrics;
        if size_changed || force_place {
            place_window(surface, positions, mode, metrics, anchor);
        }
    }
    if click_through != track.click_through || force_place {
        let _ = surface.set_click_through(click_through);
        if click_through != track.click_through {
            tracing::info!(click_through, "mini-player surface click-through applied");
        }
        track.click_through = click_through;
    }
    material_changed
}

#[cfg(test)]
mod tests {
    use super::OverlayDrag;

    #[test]
    fn physical_cursor_drag_keeps_exact_offset_across_dpi_changes() {
        let mut drag =
            OverlayDrag::from_positions((1800.0, 200.0), Some((1860.0, 220.0)), (48.0, 16.0), true);
        let p1 = drag.advance(Some((2000.0, 260.0)), (48.0, 16.0), 1.5);
        assert_eq!(p1, (1940.0, 240.0));
        let p2 = drag.advance(Some((2400.0, 320.0)), (48.0, 16.0), 1.0);
        assert_eq!(p2, (2340.0, 300.0));
    }

    #[test]
    fn captured_drag_survives_pointer_leave() {
        let captured =
            OverlayDrag::from_positions((100.0, 100.0), Some((120.0, 110.0)), (0.0, 0.0), true);
        assert!(!captured.should_end_on_leave(false));
        assert!(!captured.should_end_on_leave(true));

        let uncaptured =
            OverlayDrag::from_positions((100.0, 100.0), Some((120.0, 110.0)), (0.0, 0.0), false);
        assert!(!uncaptured.should_end_on_leave(true));
        assert!(uncaptured.should_end_on_leave(false));
    }
}
