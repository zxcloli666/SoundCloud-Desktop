use scd_miniplayer::{MiniPlayerMode, MonitorRect, PositionStore};
use scd_tray::{Point, Screen, TrayAnchor};

#[test]
fn mixed_dpi_restores_physical_pixels_on_both_sides_of_primary() {
    let dir = tempfile::tempdir().expect("tempdir");
    let primary = Screen {
        x: 0.0,
        y: 0.0,
        width: 1920.0,
        height: 1080.0,
        scale: 1.0,
    };
    let screens = [
        MonitorRect::from_screen("center", primary, true),
        MonitorRect::from_screen(
            "left",
            Screen {
                x: -2560.0,
                y: -320.0,
                width: 2560.0,
                height: 1440.0,
                scale: 1.5,
            },
            false,
        ),
        MonitorRect::from_screen(
            "right",
            Screen {
                x: 1920.0,
                width: 2560.0,
                height: 1440.0,
                scale: 2.0,
                ..primary
            },
            false,
        ),
    ];
    let anchor = TrayAnchor {
        cursor_x: Some(20.0),
        cursor_y: Some(30.0),
        rect: None,
    };
    for point in [Point { x: 2400, y: 300 }, Point { x: -1555, y: -215 }] {
        let mut store = PositionStore::load(dir.path());
        store.record_move(MiniPlayerMode::Normal, point, &screens);
        store.persist();
        let mut restored = PositionStore::load(dir.path());
        assert_eq!(
            restored.place_for_show(MiniPlayerMode::Normal, (368.0, 250.0), &anchor, &screens),
            Some(point)
        );
    }
}
