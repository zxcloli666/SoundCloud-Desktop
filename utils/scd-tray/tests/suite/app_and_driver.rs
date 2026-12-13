use crate::common;

use std::time::{Duration, Instant};

use common::{ScriptedDriver, test_harness};
use sc_app::Change;
use sc_i18n::Lang;
use scd_tray::{
    CLOSE_PROMPT_EVENT, CloseDecision, ClosePreference, MenuChange, MenuItemId, MenuState,
    RawTrayEvent, SLICE_KEY, TrayBackend, TrayShellEvent, TrayStatus,
};

const DEADLINE: Duration = Duration::from_secs(30);

async fn wait_for(what: &str, mut check: impl FnMut() -> bool) {
    let start = Instant::now();
    while start.elapsed() < DEADLINE {
        if check() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("{what} timed out");
}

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
        ..MenuState::default()
    };
    harness.handle.sync_menu(initial.clone());
    let first = driver.take_menu_changes();
    assert_eq!(first.len(), 1);

    harness.handle.sync_menu(MenuState {
        playing: true,
        ..initial.clone()
    });
    assert_eq!(
        driver.take_menu_changes(),
        vec![vec![
            MenuChange::SetText {
                id: MenuItemId::PlayPause,
                text: "Pause".into(),
            },
            MenuChange::SetIcon {
                id: MenuItemId::PlayPause,
                icon: Some("media-playback-pause"),
            },
        ]]
    );

    harness.handle.sync_menu(MenuState {
        playing: true,
        liked: true,
        ..initial.clone()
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
        ..initial.clone()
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
    assert!(lang_changes[0].contains(&MenuChange::SetText {
        id: MenuItemId::PlayPause,
        text: "Пауза".into(),
    }));
    assert!(lang_changes[0].contains(&MenuChange::SetText {
        id: MenuItemId::Like,
        text: "Лайкнуть".into(),
    }));
    assert!(lang_changes[0].contains(&MenuChange::SetText {
        id: MenuItemId::Quality,
        text: "Качество".into(),
    }));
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
            close_prompt_open: false,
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
    wait_for("availability offline", || {
        !harness.handle.status().available
    })
    .await;
    assert_eq!(
        harness.handle.status(),
        TrayStatus {
            available: false,
            backend: TrayBackend::Native,
            reason: Some("watcher offline".into()),
            close_decision: CloseDecision::Quit,
            close_prompt_open: false,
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
    wait_for("availability online", || harness.handle.status().available).await;
    assert_eq!(harness.handle.close_decision(), CloseDecision::Ask);
    assert_eq!(
        *harness.availability.lock().unwrap(),
        vec![true, false, true]
    );
}

#[tokio::test]
async fn set_unread_pushes_dotted_icon_and_clears_back_to_base_icon() {
    let driver = ScriptedDriver::native();
    let harness = test_harness(driver.clone());
    let base = scd_tray::default_icon();
    let dotted = base.with_unread_dot();
    assert_ne!(base, dotted);

    harness.handle.set_unread(true);
    harness.handle.set_unread(true);
    assert_eq!(driver.take_icons(), vec![dotted]);

    harness.handle.set_unread(false);
    harness.handle.set_unread(false);
    assert_eq!(driver.take_icons(), vec![base]);
}
