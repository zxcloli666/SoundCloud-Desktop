mod common;

use std::time::Duration;

use common::{ScriptedDriver, test_harness};
use sc_app::Change;
use sc_i18n::Lang;
use scd_tray::{
    CLOSE_PROMPT_EVENT, CloseDecision, ClosePreference, LeftClickAction, MenuChange, MenuItemId,
    MenuState, POPOVER_EVENT, PopoverTrigger, RawTrayEvent, SLICE_KEY, TrayAction, TrayAnchor,
    TrayBackend, TrayRect, TrayShellEvent, TrayStatus,
};

#[tokio::test]
async fn updates_menu_incrementally_through_driver_seam() {
    let driver = ScriptedDriver::native();
    let harness = test_harness(driver.clone());
    assert_eq!(*harness.availability.lock().unwrap(), vec![true]);

    let initial = MenuState {
        lang: Lang::En,
        has_track: true,
        playing: false,
        liked: false,
        can_like: true,
    };
    harness.handle.sync_menu(initial);
    let first = driver.take_menu_changes();
    assert_eq!(first.len(), 1);

    harness.handle.sync_menu(MenuState {
        playing: true,
        ..initial
    });
    assert_eq!(
        driver.take_menu_changes(),
        vec![vec![MenuChange::SetText {
            id: MenuItemId::PlayPause,
            text: "Pause".into(),
        }]]
    );

    harness.handle.sync_menu(MenuState {
        playing: true,
        liked: true,
        ..initial
    });
    assert_eq!(
        driver.take_menu_changes(),
        vec![vec![MenuChange::SetChecked {
            id: MenuItemId::Like,
            checked: true,
        }]]
    );

    harness.handle.sync_menu(MenuState {
        playing: true,
        liked: true,
        ..initial
    });
    assert!(driver.take_menu_changes().is_empty());

    harness.handle.sync_menu(MenuState {
        lang: Lang::Ru,
        playing: true,
        liked: true,
        ..initial
    });
    let lang_changes = driver.take_menu_changes();
    assert_eq!(lang_changes.len(), 1);
    assert_eq!(lang_changes[0].len(), 7);
    assert!(lang_changes[0].contains(&MenuChange::SetText {
        id: MenuItemId::PlayPause,
        text: "Пауза".into(),
    }));
    assert!(lang_changes[0].contains(&MenuChange::SetText {
        id: MenuItemId::Like,
        text: "Лайкнуть".into(),
    }));
}

#[tokio::test]
async fn left_click_respects_setting_and_emits_anchor_event() {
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
    let shell_event = tokio::time::timeout(Duration::from_secs(1), shell.recv())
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
    let action = tokio::time::timeout(Duration::from_secs(1), harness.actions.recv())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(action, TrayAction::ToggleMiniPlayer);

    let bus_event = tokio::time::timeout(Duration::from_secs(1), bus.recv())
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

    harness.handle.set_left_click(LeftClickAction::ShowWindow);
    harness
        .events
        .send(RawTrayEvent::LeftClick {
            cursor: Some((1111.0, 19.0)),
            rect: Some(rect),
        })
        .unwrap();
    let shell_event = tokio::time::timeout(Duration::from_secs(1), shell.recv())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(shell_event, TrayShellEvent::ShowWindow);
}

#[tokio::test]
async fn close_policy_availability_and_status_slice_stay_in_sync() {
    let driver = ScriptedDriver::native();
    let harness = test_harness(driver);
    let mut shell = harness.handle.shell_events();
    let mut bus = harness.app.store().bus().subscribe();

    let initial: TrayStatus = serde_json::from_value(
        harness
            .app
            .store()
            .snapshot(&[SLICE_KEY.to_owned()])
            .slices
            .into_iter()
            .find(|slice| &*slice.key == SLICE_KEY)
            .unwrap()
            .value
            .as_ref()
            .clone(),
    )
    .unwrap();
    assert_eq!(
        initial,
        TrayStatus {
            available: true,
            backend: TrayBackend::Native,
            reason: None,
            close_decision: CloseDecision::HideToTray,
        }
    );

    harness.handle.set_close_preference(ClosePreference::Ask);
    assert_eq!(harness.handle.request_close(), CloseDecision::Ask);
    assert_eq!(shell.try_recv().unwrap(), TrayShellEvent::AskClose);
    let mut saw_prompt = false;
    while let Ok(change) = bus.try_recv() {
        if let Change::Event(event) = change
            && &*event.name == CLOSE_PROMPT_EVENT
        {
            saw_prompt = true;
        }
    }
    assert!(saw_prompt);

    harness
        .events
        .send(RawTrayEvent::AvailabilityChanged {
            available: false,
            reason: Some("watcher offline".into()),
        })
        .unwrap();
    tokio::time::sleep(Duration::from_millis(40)).await;
    assert_eq!(
        harness.handle.status(),
        TrayStatus {
            available: false,
            backend: TrayBackend::Native,
            reason: Some("watcher offline".into()),
            close_decision: CloseDecision::Quit,
        }
    );
    assert_eq!(harness.handle.close_decision(), CloseDecision::Quit);
    assert_eq!(*harness.availability.lock().unwrap(), vec![true, false]);

    harness
        .events
        .send(RawTrayEvent::AvailabilityChanged {
            available: true,
            reason: None,
        })
        .unwrap();
    tokio::time::sleep(Duration::from_millis(40)).await;
    assert_eq!(harness.handle.close_decision(), CloseDecision::Ask);
    assert_eq!(
        *harness.availability.lock().unwrap(),
        vec![true, false, true]
    );
}

#[tokio::test]
async fn unavailable_driver_reports_false_and_reason_and_rpc_works() {
    let driver = ScriptedDriver::unavailable("no dbus session");
    let harness = test_harness(driver.clone());
    assert_eq!(*harness.availability.lock().unwrap(), vec![false]);
    assert_eq!(
        harness.handle.status(),
        TrayStatus {
            available: false,
            backend: TrayBackend::Unavailable,
            reason: Some("no dbus session".into()),
            close_decision: CloseDecision::Quit,
        }
    );

    let mut shell = harness.handle.shell_events();
    let status: TrayStatus = serde_json::from_value(
        harness
            .app
            .dispatch("tray.status", serde_json::Value::Null)
            .await
            .unwrap(),
    )
    .unwrap();
    assert!(!status.available);
    assert_eq!(status.reason.as_deref(), Some("no dbus session"));

    harness
        .app
        .dispatch("tray.show_window", serde_json::Value::Null)
        .await
        .unwrap();
    assert_eq!(shell.try_recv().unwrap(), TrayShellEvent::ShowWindow);

    harness
        .app
        .dispatch("tray.hide_popover", serde_json::Value::Null)
        .await
        .unwrap();
    assert_eq!(shell.try_recv().unwrap(), TrayShellEvent::HidePopover);

    harness
        .app
        .dispatch("tray.start_drag", serde_json::Value::Null)
        .await
        .unwrap();
    assert_eq!(shell.try_recv().unwrap(), TrayShellEvent::StartPopoverDrag);

    harness
        .app
        .dispatch("tray.report_dpr", serde_json::json!({ "dpr": 1.25 }))
        .await
        .unwrap();
    assert_eq!(
        shell.try_recv().unwrap(),
        TrayShellEvent::PopoverDpr { dpr: 1.25 }
    );

    let bad = harness
        .app
        .dispatch("tray.report_dpr", serde_json::json!({ "dpr": -1.0 }))
        .await
        .unwrap_err();
    assert_eq!(bad.code, "bad_args");

    harness.handle.shutdown();
    assert_eq!(driver.shutdown_count(), 1);
}
