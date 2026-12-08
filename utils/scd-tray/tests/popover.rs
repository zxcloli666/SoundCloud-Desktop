use scd_tray::{
    POPOVER_GAP, POPOVER_MARGIN, Point, PopoverSpec, Screen, TrayAnchor, TrayRect, anchored, fit,
};

const W: f64 = 384.0;
const H: f64 = 248.0;
const SIZE: (f64, f64) = (W, H);
const SPEC: PopoverSpec = PopoverSpec {
    size: SIZE,
    gap: POPOVER_GAP,
    margin: POPOVER_MARGIN,
};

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
fn anchor_placement_handles_top_bottom_rect_and_corner() {
    let screens = [screen(0.0, 0.0, 1920.0, 1080.0, 2.0)];

    let top = TrayAnchor {
        cursor_x: Some(1000.0),
        cursor_y: Some(24.0),
        rect: None,
    };
    let top_point = anchored(&top, SPEC, &screens, Some(0)).unwrap();
    assert_eq!(
        top_point,
        Point {
            x: (1000.0 - W * 2.0 / 2.0) as i32,
            y: (24.0 + POPOVER_GAP * 2.0) as i32,
        }
    );

    let bottom = TrayAnchor {
        cursor_x: Some(1000.0),
        cursor_y: Some(1050.0),
        rect: None,
    };
    let bottom_point = anchored(&bottom, SPEC, &screens, Some(0)).unwrap();
    assert_eq!(
        bottom_point,
        Point {
            x: (1000.0 - W * 2.0 / 2.0) as i32,
            y: (1050.0 - H * 2.0 - POPOVER_GAP * 2.0) as i32,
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
    let rect_point = anchored(&rect_only, SPEC, &screens, Some(0)).unwrap();
    assert_eq!(
        rect_point,
        Point {
            x: (1112.0 - W * 2.0 / 2.0) as i32,
            y: (22.0 + POPOVER_GAP * 2.0) as i32,
        }
    );

    let corner = TrayAnchor {
        cursor_x: None,
        cursor_y: None,
        rect: None,
    };
    let corner_point = anchored(&corner, SPEC, &screens, Some(0)).unwrap();
    let expected_x = (1920.0 - W * 2.0 - POPOVER_MARGIN * 2.0) as i32;
    let expected_y = (1080.0 - POPOVER_MARGIN * 2.0 - H * 2.0 - POPOVER_GAP * 2.0) as i32;
    assert_eq!(
        corner_point,
        Point {
            x: expected_x,
            y: expected_y,
        }
    );
}
