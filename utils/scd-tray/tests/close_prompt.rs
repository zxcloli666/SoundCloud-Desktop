mod common;

use std::sync::{Arc, Mutex};

use common::{ScriptedDriver, test_harness, test_harness_with};
use scd_tray::{
    CLOSE_PROMPT_EVENT, CLOSE_SAVE_FAILED_EVENT, CloseDecision, ClosePreference, ClosePromptAction,
    CloseSaveFailedNotice, TrayAction, TrayShellEvent,
};
use serde_json::{Value, json};

#[tokio::test]
async fn close_prompt_persists_in_slice_does_not_stack_and_clears_on_answer() {
    let harness = test_harness(ScriptedDriver::native());
    let mut events = harness.app.store().bus().subscribe_events();
    let mut shell = harness.handle.shell_events();

    harness.handle.set_close_preference(ClosePreference::Ask);
    assert!(!harness.handle.status().close_prompt_open);

    assert_eq!(harness.handle.request_close(), CloseDecision::Ask);
    assert!(harness.handle.status().close_prompt_open);
    assert!(matches!(
        events.try_recv().ok(),
        Some(ev) if &*ev.name == CLOSE_PROMPT_EVENT
    ));
    assert_eq!(shell.try_recv().ok(), Some(TrayShellEvent::AskClose));

    assert_eq!(harness.handle.request_close(), CloseDecision::Ask);
    assert!(harness.handle.status().close_prompt_open);
    assert!(events.try_recv().is_err());
    assert!(shell.try_recv().is_err());

    harness
        .app
        .dispatch("tray.dismiss_close_prompt", Value::Null)
        .await
        .unwrap();
    assert!(!harness.handle.status().close_prompt_open);

    assert_eq!(harness.handle.request_close(), CloseDecision::Ask);
    assert!(harness.handle.status().close_prompt_open);
    let _ = events.try_recv();
    let _ = shell.try_recv();
    harness
        .app
        .dispatch("tray.hide_window", Value::Null)
        .await
        .unwrap();
    assert!(!harness.handle.status().close_prompt_open);
    assert_eq!(shell.try_recv().ok(), Some(TrayShellEvent::HideWindow));

    assert_eq!(harness.handle.request_close(), CloseDecision::Ask);
    assert!(harness.handle.status().close_prompt_open);
    let _ = events.try_recv();
    let _ = shell.try_recv();
    harness
        .app
        .dispatch("tray.quit", Value::Null)
        .await
        .unwrap();
    assert!(!harness.handle.status().close_prompt_open);
    assert_eq!(shell.try_recv().ok(), Some(TrayShellEvent::Quit));
}

#[tokio::test]
async fn close_prompt_choose_remember_off_hides_or_quits_without_saving() {
    let saved: Arc<Mutex<Vec<ClosePromptAction>>> = Arc::new(Mutex::new(Vec::new()));
    let saved_sink = Arc::clone(&saved);
    let mut harness = test_harness_with(ScriptedDriver::native(), move |cfg| {
        cfg.on_close_save(move |action| {
            let sink = Arc::clone(&saved_sink);
            async move {
                sink.lock().unwrap().push(action);
                Ok(())
            }
        })
    });
    let mut shell = harness.handle.shell_events();
    harness.handle.set_close_preference(ClosePreference::Ask);

    assert_eq!(harness.handle.request_close(), CloseDecision::Ask);
    assert_eq!(shell.try_recv().ok(), Some(TrayShellEvent::AskClose));

    harness
        .app
        .dispatch(
            "tray.close_prompt_choose",
            json!({ "action": "tray", "remember": false }),
        )
        .await
        .unwrap();
    assert!(saved.lock().unwrap().is_empty());
    assert!(!harness.handle.status().close_prompt_open);
    assert_eq!(harness.handle.close_decision(), CloseDecision::Ask);
    assert_eq!(shell.try_recv().ok(), Some(TrayShellEvent::HideWindow));

    assert_eq!(harness.handle.request_close(), CloseDecision::Ask);
    assert_eq!(shell.try_recv().ok(), Some(TrayShellEvent::AskClose));

    harness
        .app
        .dispatch(
            "tray.close_prompt_choose",
            json!({ "action": "quit", "remember": false }),
        )
        .await
        .unwrap();
    assert!(saved.lock().unwrap().is_empty());
    assert!(!harness.handle.status().close_prompt_open);
    assert_eq!(harness.handle.close_decision(), CloseDecision::Ask);
    assert_eq!(shell.try_recv().ok(), Some(TrayShellEvent::Quit));
    assert_eq!(harness.actions.try_recv().ok(), Some(TrayAction::Quit));
}

#[tokio::test]
async fn close_prompt_choose_remember_on_saves_first_clears_prompt_then_acts() {
    let saved: Arc<Mutex<Vec<ClosePromptAction>>> = Arc::new(Mutex::new(Vec::new()));
    let saved_sink = Arc::clone(&saved);
    let harness = test_harness_with(ScriptedDriver::native(), move |cfg| {
        cfg.on_close_save(move |action| {
            let sink = Arc::clone(&saved_sink);
            async move {
                sink.lock().unwrap().push(action);
                Ok(())
            }
        })
    });
    let mut shell = harness.handle.shell_events();
    let mut events = harness.app.store().bus().subscribe_events();
    harness.handle.set_close_preference(ClosePreference::Ask);

    assert_eq!(harness.handle.request_close(), CloseDecision::Ask);
    assert_eq!(shell.try_recv().ok(), Some(TrayShellEvent::AskClose));
    let _ = events.try_recv();

    harness
        .app
        .dispatch(
            "tray.close_prompt_choose",
            json!({ "action": "tray", "remember": true }),
        )
        .await
        .unwrap();
    assert_eq!(*saved.lock().unwrap(), vec![ClosePromptAction::Tray]);
    assert!(!harness.handle.status().close_prompt_open);
    assert_eq!(harness.handle.close_decision(), CloseDecision::HideToTray);
    assert_eq!(shell.try_recv().ok(), Some(TrayShellEvent::HideWindow));
    assert!(events.try_recv().is_err());

    assert_eq!(harness.handle.request_close(), CloseDecision::HideToTray);
    assert!(!harness.handle.status().close_prompt_open);
    assert!(shell.try_recv().is_err());
}

#[tokio::test]
async fn close_prompt_choose_save_failure_emits_event_and_still_hides_or_quits() {
    let mut harness = test_harness_with(ScriptedDriver::native(), |cfg| {
        cfg.on_close_save(|_| async { Err("disk full".to_owned()) })
    });
    let mut shell = harness.handle.shell_events();
    let mut events = harness.app.store().bus().subscribe_events();
    harness.handle.set_close_preference(ClosePreference::Ask);

    assert_eq!(harness.handle.request_close(), CloseDecision::Ask);
    assert_eq!(shell.try_recv().ok(), Some(TrayShellEvent::AskClose));
    let _ = events.try_recv();

    harness
        .app
        .dispatch(
            "tray.close_prompt_choose",
            json!({ "action": "tray", "remember": true }),
        )
        .await
        .unwrap();
    assert!(!harness.handle.status().close_prompt_open);
    assert_eq!(harness.handle.close_decision(), CloseDecision::Ask);
    assert_eq!(shell.try_recv().ok(), Some(TrayShellEvent::HideWindow));
    let ev = events.try_recv().expect("save failed event");
    assert_eq!(&*ev.name, CLOSE_SAVE_FAILED_EVENT);
    let parsed: CloseSaveFailedNotice = serde_json::from_value((*ev.payload).clone()).unwrap();
    assert_eq!(parsed.reason, "disk full");

    assert_eq!(harness.handle.request_close(), CloseDecision::Ask);
    assert_eq!(shell.try_recv().ok(), Some(TrayShellEvent::AskClose));
    let _ = events.try_recv();

    harness
        .app
        .dispatch(
            "tray.close_prompt_choose",
            json!({ "action": "quit", "remember": true }),
        )
        .await
        .unwrap();
    assert!(!harness.handle.status().close_prompt_open);
    assert_eq!(harness.handle.close_decision(), CloseDecision::Ask);
    assert_eq!(shell.try_recv().ok(), Some(TrayShellEvent::Quit));
    assert_eq!(harness.actions.try_recv().ok(), Some(TrayAction::Quit));
    let ev = events.try_recv().expect("save failed event on quit");
    assert_eq!(&*ev.name, CLOSE_SAVE_FAILED_EVENT);
}
