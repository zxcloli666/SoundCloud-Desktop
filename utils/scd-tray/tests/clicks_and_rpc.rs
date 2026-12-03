mod common;

use std::time::Duration;

use common::{ScriptedDriver, test_harness};
use sc_app::Change;
use scd_tray::{
    LeftClickAction, NAVIGATE_EVENT, OpenRouteArgs, POPOVER_EVENT, PopoverTrigger, RawTrayEvent,
    TrayAction, TrayAnchor, TrayRect, TrayShellEvent, TrayStatus,
};

const DEADLINE: Duration = Duration::from_secs(30);

#[tokio::test]
async fn click_routing_left_opens_popover_and_right_opens_menu() {
    let driver = ScriptedDriver::native();
    let mut harness = test_harness(driver);
    let mut shell = harness.handle.shell_events();
    let mut bus = harness.app.store().bus().subscribe();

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
        TrayShellEvent::TogglePopover {
            anchor: expected_anchor,
            trigger: PopoverTrigger::Click,
        }
    );
    let action = tokio::time::timeout(DEADLINE, harness.actions.recv())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(action, TrayAction::ToggleMiniPlayer);

    let bus_event = tokio::time::timeout(DEADLINE, bus.recv())
        .await
        .unwrap()
        .unwrap();
    match bus_event {
        Change::Event(event) => {
            assert_eq!(&*event.name, POPOVER_EVENT);
            let parsed: TrayAnchor =
                serde_json::from_value(event.payload.as_ref().clone()).unwrap();
            assert_eq!(parsed, expected_anchor);
        }
        other => panic!("expected popover event, got {other:?}"),
    }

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
async fn rpc_methods_cover_popover_menu_navigate_and_quit() {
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
    assert!(!status.popover_open);

    harness
        .app
        .dispatch("tray.toggle_popover", serde_json::Value::Null)
        .await
        .unwrap();
    assert!(harness.handle.status().popover_open);
    assert!(matches!(
        shell.try_recv().unwrap(),
        TrayShellEvent::TogglePopover {
            trigger: PopoverTrigger::Menu,
            ..
        }
    ));

    harness
        .app
        .dispatch("tray.hide_popover", serde_json::Value::Null)
        .await
        .unwrap();
    assert!(!harness.handle.status().popover_open);
    assert_eq!(shell.try_recv().unwrap(), TrayShellEvent::HidePopover);

    harness
        .app
        .dispatch("tray.hide_menu", serde_json::Value::Null)
        .await
        .unwrap();
    assert_eq!(shell.try_recv().unwrap(), TrayShellEvent::HideMenu);

    harness
        .app
        .dispatch(
            "tray.open_route",
            serde_json::json!({ "route": "settings" }),
        )
        .await
        .unwrap();
    assert_eq!(shell.try_recv().unwrap(), TrayShellEvent::ShowWindow);
    assert_eq!(
        shell.try_recv().unwrap(),
        TrayShellEvent::Navigate {
            route: "settings".into(),
        }
    );
    let mut nav = None;
    while let Ok(change) = bus.try_recv() {
        if let Change::Event(event) = change
            && &*event.name == NAVIGATE_EVENT
        {
            nav = Some(
                serde_json::from_value::<OpenRouteArgs>(event.payload.as_ref().clone()).unwrap(),
            );
        }
    }
    assert_eq!(
        nav,
        Some(OpenRouteArgs {
            route: "settings".into(),
        })
    );

    harness
        .app
        .dispatch("tray.quit", serde_json::Value::Null)
        .await
        .unwrap();
    assert_eq!(shell.try_recv().unwrap(), TrayShellEvent::Quit);

    let bad = harness
        .app
        .dispatch("tray.report_dpr", serde_json::json!({ "dpr": -1.0 }))
        .await
        .unwrap_err();
    assert_eq!(bad.code, "bad_args");

    let bad_route = harness
        .app
        .dispatch("tray.open_route", serde_json::json!({ "route": "  " }))
        .await
        .unwrap_err();
    assert_eq!(bad_route.code, "bad_args");

    harness.handle.shutdown();
    assert_eq!(driver.shutdown_count(), 1);
}
