use std::time::{Duration, Instant};

use scd_tray::{
    MACOS_REOPEN_GUARD, MenuGuard, MonitorBounds, Point, TRAY_MENU_GAP_MACOS,
    TRAY_MENU_GAP_WINDOWS, TRAY_MENU_MARGIN, TRAY_MENU_WIDTH_MACOS, TRAY_MENU_WIDTH_WINDOWS,
    TaskbarEdge, TrayAnchor, TrayRect, WINDOWS_REOPEN_GUARD, WINDOWS_SETTLE, WorkArea,
    detect_taskbar_edge, pick_monitor, place_flyout, place_under_status_item,
};

fn anchor_rect(x: f64, y: f64, width: u32, height: u32) -> TrayAnchor {
    TrayAnchor {
        cursor_x: None,
        cursor_y: None,
        rect: Some(TrayRect {
            x,
            y,
            width,
            height,
        }),
    }
}

#[test]
fn flyout_placement_handles_taskbar_on_all_four_edges() {
    let size = (TRAY_MENU_WIDTH_WINDOWS, 380.0);
    let monitor = WorkArea {
        x: 0.0,
        y: 0.0,
        width: 1920.0,
        height: 1080.0,
    };

    let bottom_bounds = MonitorBounds {
        monitor,
        work: WorkArea {
            x: 0.0,
            y: 0.0,
            width: 1920.0,
            height: 1032.0,
        },
        scale: 1.0,
    };
    let bottom_anchor = anchor_rect(1800.0, 1040.0, 24, 32);
    assert_eq!(
        detect_taskbar_edge(&bottom_anchor, bottom_bounds),
        TaskbarEdge::Bottom
    );
    let p_bottom = place_flyout(
        &bottom_anchor,
        size,
        bottom_bounds,
        TRAY_MENU_GAP_WINDOWS,
        TRAY_MENU_MARGIN,
    );
    assert_eq!(
        p_bottom,
        Point {
            x: 1592,
            y: (1032.0 - 380.0 - TRAY_MENU_GAP_WINDOWS) as i32,
        }
    );

    let top_bounds = MonitorBounds {
        monitor,
        work: WorkArea {
            x: 0.0,
            y: 48.0,
            width: 1920.0,
            height: 1032.0,
        },
        scale: 1.0,
    };
    let top_anchor = anchor_rect(1600.0, 8.0, 24, 32);
    assert_eq!(
        detect_taskbar_edge(&top_anchor, top_bounds),
        TaskbarEdge::Top
    );
    let p_top = place_flyout(
        &top_anchor,
        size,
        top_bounds,
        TRAY_MENU_GAP_WINDOWS,
        TRAY_MENU_MARGIN,
    );
    assert_eq!(
        p_top,
        Point {
            x: 1452,
            y: (48.0 + TRAY_MENU_GAP_WINDOWS) as i32,
        }
    );

    let left_bounds = MonitorBounds {
        monitor,
        work: WorkArea {
            x: 64.0,
            y: 0.0,
            width: 1856.0,
            height: 1080.0,
        },
        scale: 1.0,
    };
    let left_anchor = anchor_rect(12.0, 900.0, 40, 24);
    assert_eq!(
        detect_taskbar_edge(&left_anchor, left_bounds),
        TaskbarEdge::Left
    );
    let p_left = place_flyout(
        &left_anchor,
        size,
        left_bounds,
        TRAY_MENU_GAP_WINDOWS,
        TRAY_MENU_MARGIN,
    );
    assert_eq!(
        p_left,
        Point {
            x: (64.0 + TRAY_MENU_GAP_WINDOWS) as i32,
            y: (1080.0 - 380.0 - TRAY_MENU_MARGIN) as i32,
        }
    );

    let right_bounds = MonitorBounds {
        monitor,
        work: WorkArea {
            x: 0.0,
            y: 0.0,
            width: 1856.0,
            height: 1080.0,
        },
        scale: 1.0,
    };
    let right_anchor = anchor_rect(1868.0, 500.0, 40, 24);
    assert_eq!(
        detect_taskbar_edge(&right_anchor, right_bounds),
        TaskbarEdge::Right
    );
    let p_right = place_flyout(
        &right_anchor,
        size,
        right_bounds,
        TRAY_MENU_GAP_WINDOWS,
        TRAY_MENU_MARGIN,
    );
    assert_eq!(
        p_right,
        Point {
            x: (1856.0 - TRAY_MENU_WIDTH_WINDOWS - TRAY_MENU_GAP_WINDOWS) as i32,
            y: (512.0 - 190.0) as i32,
        }
    );
}

#[test]
fn flyout_placement_handles_multi_monitor_and_hidpi_work_areas() {
    let primary = MonitorBounds {
        monitor: WorkArea {
            x: 0.0,
            y: 0.0,
            width: 1920.0,
            height: 1080.0,
        },
        work: WorkArea {
            x: 0.0,
            y: 0.0,
            width: 1920.0,
            height: 1040.0,
        },
        scale: 1.0,
    };
    let secondary = MonitorBounds {
        monitor: WorkArea {
            x: 1920.0,
            y: 0.0,
            width: 3840.0,
            height: 2160.0,
        },
        work: WorkArea {
            x: 1920.0,
            y: 0.0,
            width: 3840.0,
            height: 2064.0,
        },
        scale: 2.0,
    };
    let monitors = [primary, secondary];
    let anchor = anchor_rect(5600.0, 2080.0, 48, 64);
    let chosen = pick_monitor(&monitors, &anchor).unwrap();
    assert_eq!(chosen, secondary);

    let p = place_flyout(
        &anchor,
        (TRAY_MENU_WIDTH_WINDOWS, 400.0),
        chosen,
        TRAY_MENU_GAP_WINDOWS,
        TRAY_MENU_MARGIN,
    );
    let w = TRAY_MENU_WIDTH_WINDOWS * 2.0;
    let h = 400.0 * 2.0;
    let gap = TRAY_MENU_GAP_WINDOWS * 2.0;
    let margin = TRAY_MENU_MARGIN * 2.0;
    assert!(f64::from(p.x) >= chosen.work.x + margin);
    assert!(f64::from(p.x) + w <= chosen.work.right() - margin);
    assert_eq!(p.y, (chosen.work.bottom() - h - gap) as i32);
}

#[test]
fn macos_placement_anchors_under_status_item_and_clamps_to_work_area() {
    let work = WorkArea {
        x: 0.0,
        y: 25.0,
        width: 1440.0,
        height: 875.0,
    };
    let anchor = anchor_rect(1390.0, 0.0, 28, 25);
    let p = place_under_status_item(
        &anchor,
        (TRAY_MENU_WIDTH_MACOS, 376.0),
        work,
        TRAY_MENU_GAP_MACOS,
        TRAY_MENU_MARGIN,
    );
    assert_eq!(
        p,
        Point {
            x: (1440.0 - TRAY_MENU_WIDTH_MACOS - TRAY_MENU_MARGIN) as i32,
            y: (25.0 + TRAY_MENU_GAP_MACOS) as i32,
        }
    );
}

#[test]
fn macos_reopen_guard_blocks_within_150ms_and_allows_after() {
    let t0 = Instant::now();
    let mut guard = MenuGuard::macos();
    assert!(guard.can_open(t0));
    guard.mark_opened(t0);
    assert!(!guard.can_open(t0));
    guard.mark_hidden(t0 + Duration::from_millis(10));

    assert!(
        !guard.can_open(
            t0 + Duration::from_millis(10) + MACOS_REOPEN_GUARD - Duration::from_millis(1)
        )
    );
    assert!(guard.can_open(t0 + Duration::from_millis(10) + MACOS_REOPEN_GUARD));
}

#[test]
fn windows_guard_enforces_180ms_settle_and_250ms_reopen_guard() {
    let t0 = Instant::now();
    let mut guard = MenuGuard::windows();
    assert!(guard.can_open(t0));
    guard.mark_opened(t0);

    assert!(!guard.should_dismiss_on_inactive(t0 + WINDOWS_SETTLE - Duration::from_millis(1)));
    assert!(guard.should_dismiss_on_inactive(t0 + WINDOWS_SETTLE));

    let hide_at = t0 + WINDOWS_SETTLE;
    guard.mark_hidden(hide_at);
    assert!(!guard.can_open(hide_at + WINDOWS_REOPEN_GUARD - Duration::from_millis(1)));
    assert!(guard.can_open(hide_at + WINDOWS_REOPEN_GUARD));
}
