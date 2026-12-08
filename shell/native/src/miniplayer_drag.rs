use scd_miniplayer::{MiniPlayerGameLook, MiniPlayerMode, MonitorRect, PositionStore};
use scd_surface::{PointerButton, SurfaceEvent, SurfaceInput, SurfaceWindow, WindowMode};
use scd_tray::TrayAnchor;

use crate::miniplayer_watch::{
    layout_metrics, logical_to_physical, monitor_scale_at, surface_material_for, surface_mode_for,
};

pub(crate) struct OverlayDrag {
    offset_x: f64,
    offset_y: f64,
    last_local: (f32, f32),
    win_pos: (f64, f64),
    use_cursor: bool,
}

pub(crate) fn begin_drag(surface: &SurfaceWindow, event: &SurfaceEvent) -> Option<OverlayDrag> {
    if surface.click_through() {
        return None;
    }
    if surface.mode() == WindowMode::Normal {
        let _ = surface.window().drag_window();
        return None;
    }
    let local = match event {
        SurfaceEvent::Input(SurfaceInput::PointerDown { x, y, .. }) => (*x, *y),
        _ => (0.0, 0.0),
    };
    let win_pos = surface.outer_position().unwrap_or((0.0, 0.0));
    if let Some((cx, cy)) = surface.cursor_position() {
        Some(OverlayDrag {
            offset_x: cx - win_pos.0,
            offset_y: cy - win_pos.1,
            last_local: local,
            win_pos,
            use_cursor: true,
        })
    } else {
        Some(OverlayDrag {
            offset_x: 0.0,
            offset_y: 0.0,
            last_local: local,
            win_pos,
            use_cursor: false,
        })
    }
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
            let (nx, ny) = if drag.use_cursor
                && let Some((cx, cy)) = surface.cursor_position()
            {
                (cx - drag.offset_x, cy - drag.offset_y)
            } else {
                let dx = f64::from(*x - drag.last_local.0);
                let dy = f64::from(*y - drag.last_local.1);
                drag.last_local = (*x, *y);
                (drag.win_pos.0 + dx, drag.win_pos.1 + dy)
            };
            drag.win_pos = (nx, ny);
            surface.set_position(nx, ny);
            true
        }
        SurfaceEvent::Input(
            SurfaceInput::PointerUp {
                button: PointerButton::Left,
                ..
            }
            | SurfaceInput::PointerLeave,
        ) => {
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
    let Some((lx, ly)) = surface.outer_position() else {
        return;
    };
    let monitors = MonitorRect::from_surface(&surface.monitors());
    let pt = logical_to_physical(lx, ly, &monitors, surface.scale_factor());
    positions.record_move(mode, pt, &monitors);
}

pub(crate) fn place_window(
    surface: &mut SurfaceWindow,
    positions: &mut PositionStore,
    mode: MiniPlayerMode,
    look: MiniPlayerGameLook,
    anchor: &TrayAnchor,
) {
    let (w, h, _) = layout_metrics(mode, look);
    let monitors = MonitorRect::from_surface(&surface.monitors());
    if let Some(pt) = positions.place_for_show(mode, (w, h), anchor, &monitors) {
        let sc = monitor_scale_at(pt, &monitors, surface.scale_factor());
        surface.set_position(f64::from(pt.x) / sc, f64::from(pt.y) / sc);
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn sync_surface_props(
    surface: &mut SurfaceWindow,
    positions: &mut PositionStore,
    anchor: &TrayAnchor,
    last_mode: &mut MiniPlayerMode,
    last_look: &mut MiniPlayerGameLook,
    last_solid: &mut bool,
    last_click_through: &mut bool,
    mode: MiniPlayerMode,
    look: MiniPlayerGameLook,
    solid: bool,
    click_through: bool,
    force_place: bool,
) {
    let mode_changed = mode != *last_mode;
    let size_changed = mode_changed || look != *last_look;
    if mode_changed && !force_place {
        record_position(surface, positions, *last_mode);
        positions.persist();
    }
    if solid != *last_solid {
        let _ = surface.set_material(surface_material_for(solid));
        *last_solid = solid;
    }
    if mode_changed {
        let target_mode = if mode == MiniPlayerMode::Game && !surface.capabilities().on_top_no_focus
        {
            WindowMode::Normal
        } else {
            surface_mode_for(mode)
        };
        let _ = surface.set_mode(target_mode);
        *last_mode = mode;
    }
    if size_changed || force_place {
        let (w, h, r) = layout_metrics(mode, look);
        surface.set_size(w, h);
        surface.set_corner_radius(r);
        *last_look = look;
        place_window(surface, positions, mode, look, anchor);
    }
    if click_through != *last_click_through || force_place {
        let _ = surface.set_click_through(click_through);
        *last_click_through = click_through;
    }
}
