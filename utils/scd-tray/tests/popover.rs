use std::fs;
use std::time::Duration;

use scd_tray::{
    MINI_PLAYER_FILE, POPOVER_GAP, POPOVER_H, POPOVER_MARGIN, POPOVER_W, Point, PopoverSpec,
    PopoverState, PopoverTrigger, PositionMemory, REOPEN_DEBOUNCE, Screen, ToggleDecision,
    TrayAnchor, TrayRect, anchored, fit,
};
use tempfile::TempDir;

const SIZE: (f64, f64) = (POPOVER_W, POPOVER_H);

fn screen(x: f64, y: f64, width: f64, height: f64, scale: f64) -> Screen {
    Screen {
        x,
        y,
        width,
        height,
        scale,
    }
}

#[test]
fn keeps_a_point_that_fits() {
    let screens = [screen(0.0, 0.0, 1920.0, 1080.0, 1.0)];
    let p = Point { x: 400, y: 300 };
    assert_eq!(fit(p, SIZE, &screens), Some(p));
}

#[test]
fn pulls_a_half_visible_window_back_on_screen() {
    let screens = [screen(0.0, 0.0, 1920.0, 1080.0, 1.0)];
    let p = Point { x: 1700, y: 900 };
    assert_eq!(fit(p, SIZE, &screens), Some(Point { x: 1536, y: 832 }));
}

#[test]
fn drops_a_point_from_a_detached_monitor() {
    let screens = [screen(0.0, 0.0, 1920.0, 1080.0, 1.0)];
    assert_eq!(fit(Point { x: 2500, y: 300 }, SIZE, &screens), None);
}

#[test]
fn uses_the_scale_of_the_monitor_it_lands_on() {
    let screens = [
        screen(0.0, 0.0, 1920.0, 1080.0, 1.0),
        screen(1920.0, 0.0, 3840.0, 2160.0, 2.0),
    ];
    let p = Point { x: 5200, y: 1800 };
    assert_eq!(fit(p, SIZE, &screens), Some(Point { x: 4992, y: 1664 }));
}

#[test]
fn ignores_its_own_placement_and_keeps_user_moves() {
    let memory = PositionMemory::default();
    memory.mark_placed(Point { x: 100, y: 100 });
    memory.record_move(Point { x: 101, y: 100 });
    assert_eq!(memory.chosen(), None);
    memory.record_move(Point { x: 640, y: 200 });
    assert_eq!(memory.chosen(), Some(Point { x: 640, y: 200 }));
}

#[test]
fn mini_player_json_persists_atomically_and_reloads() {
    let dir = TempDir::new().unwrap();
    let memory = PositionMemory::load(dir.path());
    assert_eq!(memory.chosen(), None);

    memory.mark_placed(Point { x: 50, y: 50 });
    memory.record_move(Point { x: 52, y: 50 });
    memory.persist();
    assert!(!dir.path().join(MINI_PLAYER_FILE).exists());

    memory.record_move(Point { x: 320, y: 180 });
    memory.persist();

    let raw = fs::read_to_string(dir.path().join(MINI_PLAYER_FILE)).unwrap();
    assert_eq!(raw, r#"{"x":320,"y":180}"#);

    let reloaded = PositionMemory::load(dir.path());
    assert_eq!(reloaded.chosen(), Some(Point { x: 320, y: 180 }));
}

#[test]
fn anchor_placement_handles_top_bottom_rect_and_corner() {
    let screens = [screen(0.0, 0.0, 1920.0, 1080.0, 2.0)];

    let top = TrayAnchor {
        cursor_x: Some(1000.0),
        cursor_y: Some(24.0),
        rect: None,
    };
    let top_point = anchored(&top, PopoverSpec::MINI_PLAYER, &screens, Some(0)).unwrap();
    assert_eq!(
        top_point,
        Point {
            x: (1000.0 - POPOVER_W * 2.0 / 2.0) as i32,
            y: (24.0 + POPOVER_GAP * 2.0) as i32,
        }
    );

    let bottom = TrayAnchor {
        cursor_x: Some(1000.0),
        cursor_y: Some(1050.0),
        rect: None,
    };
    let bottom_point = anchored(&bottom, PopoverSpec::MINI_PLAYER, &screens, Some(0)).unwrap();
    assert_eq!(
        bottom_point,
        Point {
            x: (1000.0 - POPOVER_W * 2.0 / 2.0) as i32,
            y: (1050.0 - POPOVER_H * 2.0 - POPOVER_GAP * 2.0) as i32,
        }
    );

    let rect_only = TrayAnchor {
        cursor_x: None,
        cursor_y: None,
        rect: Some(TrayRect {
            x: 1100.0,
            y: 10.0,
            width: 24,
            height: 24,
        }),
    };
    let rect_point = anchored(&rect_only, PopoverSpec::MINI_PLAYER, &screens, Some(0)).unwrap();
    assert_eq!(
        rect_point,
        Point {
            x: (1112.0 - POPOVER_W * 2.0 / 2.0) as i32,
            y: (22.0 + POPOVER_GAP * 2.0) as i32,
        }
    );

    let corner = TrayAnchor {
        cursor_x: None,
        cursor_y: None,
        rect: None,
    };
    let corner_point = anchored(&corner, PopoverSpec::MINI_PLAYER, &screens, Some(0)).unwrap();
    let expected_x = (1920.0 - POPOVER_W * 2.0 - POPOVER_MARGIN * 2.0) as i32;
    let expected_y = (1080.0 - POPOVER_MARGIN * 2.0 - POPOVER_H * 2.0 - POPOVER_GAP * 2.0) as i32;
    assert_eq!(
        corner_point,
        Point {
            x: expected_x,
            y: expected_y,
        }
    );
}

#[test]
fn reopen_debounce_blocks_only_click_within_250ms() {
    let dir = TempDir::new().unwrap();
    let state = PopoverState::load(Some(dir.path()));
    let screens = [screen(0.0, 0.0, 1920.0, 1080.0, 1.0)];
    let anchor = TrayAnchor {
        cursor_x: Some(1000.0),
        cursor_y: Some(20.0),
        rect: None,
    };

    assert!(matches!(
        state.decide_toggle(false, &anchor, PopoverTrigger::Click, &screens, Some(0)),
        ToggleDecision::Show(Some(_))
    ));
    assert_eq!(
        state.decide_toggle(true, &anchor, PopoverTrigger::Click, &screens, Some(0)),
        ToggleDecision::Hide
    );

    state.mark_hidden();
    assert_eq!(
        state.decide_toggle(false, &anchor, PopoverTrigger::Click, &screens, Some(0)),
        ToggleDecision::Debounced
    );
    assert!(matches!(
        state.decide_toggle(false, &anchor, PopoverTrigger::Menu, &screens, Some(0)),
        ToggleDecision::Show(Some(_))
    ));

    std::thread::sleep(REOPEN_DEBOUNCE + Duration::from_millis(30));
    assert!(matches!(
        state.decide_toggle(false, &anchor, PopoverTrigger::Click, &screens, Some(0)),
        ToggleDecision::Show(Some(_))
    ));
}
