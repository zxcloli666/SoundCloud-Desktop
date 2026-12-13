use crate::common;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use common::{ScriptedDriver, test_harness};
use sc_app::Change;
use scd_tray::{
    LeftClickAction, RawTrayEvent, TrayAction, TrayAnchor, TrayRect, TrayShellEvent, TrayStatus,
};

const DEADLINE: Duration = Duration::from_secs(30);

#[tokio::test]
async fn click_routing_left_opens_miniplayer_and_right_opens_menu() {
    let driver = ScriptedDriver::native();
    let mut harness = test_harness(driver);
    let mut shell = harness.handle.shell_events();

    let rect = TrayRect {
        x: 1100.0,
        y: 8.0,
        width: 22,
        height: 22,
    };
    harness
        .events
        .send(RawTrayEvent::LeftClick {
            cursor: Some((1111.0, 19.0)),
            rect: Some(rect),
        })
        .unwrap();

    let expected_anchor = TrayAnchor {
        cursor_x: Some(1111.0),
        cursor_y: Some(19.0),
        rect: Some(rect),
    };
    let shell_event = tokio::time::timeout(DEADLINE, shell.recv())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        shell_event,
        TrayShellEvent::ToggleMiniPlayer {
            anchor: expected_anchor,
        }
    );
    let action = tokio::time::timeout(DEADLINE, harness.actions.recv())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(action, TrayAction::ToggleMiniPlayer);

    harness
        .events
        .send(RawTrayEvent::RightClick {
            cursor: Some((1111.0, 19.0)),
            rect: Some(rect),
        })
        .unwrap();
    let right_event = tokio::time::timeout(DEADLINE, shell.recv())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        right_event,
        TrayShellEvent::ToggleMenu {
            anchor: expected_anchor,
        }
    );

    harness.handle.set_left_click(LeftClickAction::ShowWindow);
    harness
        .events
        .send(RawTrayEvent::LeftClick {
            cursor: Some((1111.0, 19.0)),
            rect: Some(rect),
        })
        .unwrap();
    let shell_event = tokio::time::timeout(DEADLINE, shell.recv())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(shell_event, TrayShellEvent::ShowWindow);
}

#[tokio::test]
async fn rpc_methods_cover_menu_navigate_and_quit_without_webview_popover_rpcs() {
    let driver = ScriptedDriver::unavailable("no dbus session");
    let harness = test_harness(driver.clone());
    assert_eq!(*harness.availability.lock().unwrap(), vec![false]);

    let mut shell = harness.handle.shell_events();
    let mut bus = harness.app.store().bus().subscribe();

    let status: TrayStatus = serde_json::from_value(
        harness
            .app
            .dispatch("tray.status", serde_json::Value::Null)
            .await
            .unwrap(),
    )
    .unwrap();
    assert!(!status.available);

    harness.handle.hide_menu();
    assert_eq!(shell.try_recv().unwrap(), TrayShellEvent::HideMenu);

    let routed = Arc::new(Mutex::new(Vec::<String>::new()));
    let routed_cb = Arc::clone(&routed);
    harness.handle.set_on_open_route(move |route| {
        routed_cb.lock().unwrap().push(route.to_owned());
    });
    harness.handle.open_route("settings".to_owned());
    assert_eq!(*routed.lock().unwrap(), vec!["settings".to_owned()]);
    assert_eq!(shell.try_recv().unwrap(), TrayShellEvent::ShowWindow);
    while let Ok(change) = bus.try_recv() {
        if let Change::Event(event) = change {
            assert_ne!(&*event.name, "tray.navigate");
        }
    }

    harness.handle.quit();
    assert_eq!(shell.try_recv().unwrap(), TrayShellEvent::Quit);

    for removed in [
        "tray.toggle_popover",
        "tray.hide_popover",
        "tray.start_drag",
        "tray.report_dpr",
        "tray.hide_menu",
        "tray.open_route",
        "tray.resize_menu",
        "tray.quit",
    ] {
        assert!(
            harness
                .app
                .dispatch(removed, serde_json::Value::Null)
                .await
                .is_err(),
            "{removed} must not be registered"
        );
    }

    harness.handle.shutdown();
    assert_eq!(driver.shutdown_count(), 1);
}
