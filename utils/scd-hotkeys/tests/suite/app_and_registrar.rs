use crate::common;

use std::time::Duration;

use common::{Op, ScriptedRegistrar, test_harness};
use scd_hotkeys::{
    ChordProblem, GlobalHotkeys, HotkeyAction, HotkeyBackend, HotkeyStatus, HotkeysStatus,
    HotkeysValidation, RegisterError, SLICE_KEY, VoiceKeyEvent, parse_accelerator,
};
use serde_json::{Value, json};

fn id(accelerator: &str) -> u32 {
    parse_accelerator(accelerator).unwrap().id()
}

#[tokio::test]
async fn only_the_changed_binding_is_reregistered() {
    let registrar = ScriptedRegistrar::native();
    let harness = test_harness(registrar.clone());
    let mut bindings = GlobalHotkeys::default();
    harness.handle.apply(true, &bindings);
    assert_eq!(registrar.take_ops().len(), 8);

    bindings.like = "Control+Alt+KeyL".to_owned();
    harness.handle.apply(true, &bindings);
    assert_eq!(
        registrar.take_ops(),
        vec![Op::Register(id("Control+Alt+KeyL"))]
    );

    bindings.next = "Control+Alt+KeyN".to_owned();
    harness.handle.apply(true, &bindings);
    assert_eq!(
        registrar.take_ops(),
        vec![
            Op::Unregister(id("Control+Alt+ArrowRight")),
            Op::Register(id("Control+Alt+KeyN")),
        ]
    );

    bindings.like.clear();
    harness.handle.apply(true, &bindings);
    assert_eq!(
        registrar.take_ops(),
        vec![Op::Unregister(id("Control+Alt+KeyL"))]
    );

    harness.handle.apply(true, &bindings);
    assert!(registrar.take_ops().is_empty());
}

#[tokio::test]
async fn swapping_two_bindings_unregisters_before_registering() {
    let registrar = ScriptedRegistrar::native();
    let harness = test_harness(registrar.clone());
    let mut bindings = GlobalHotkeys::default();
    harness.handle.apply(true, &bindings);
    registrar.take_ops();

    std::mem::swap(&mut bindings.next, &mut bindings.prev);
    harness.handle.apply(true, &bindings);
    let ops = registrar.take_ops();
    let right = id("Control+Alt+ArrowRight");
    let left = id("Control+Alt+ArrowLeft");
    assert_eq!(
        ops,
        vec![
            Op::Unregister(right),
            Op::Unregister(left),
            Op::Register(left),
            Op::Register(right),
        ]
    );
    let status = harness.handle.status();
    assert_eq!(
        status.statuses[&HotkeyAction::Next],
        HotkeyStatus::Registered
    );
    assert_eq!(
        status.statuses[&HotkeyAction::Prev],
        HotkeyStatus::Registered
    );
}

#[tokio::test]
async fn status_slice_reports_registered_taken_unsupported_and_backend() {
    let registrar = ScriptedRegistrar::native();
    registrar.fail("Control+Alt+ArrowRight", RegisterError::Taken);
    registrar.fail("Control+Alt+ArrowLeft", RegisterError::Unsupported);
    let harness = test_harness(registrar);

    let bindings = GlobalHotkeys::default();
    harness.handle.apply(true, &bindings);

    let slice_val = harness.app.store().get(SLICE_KEY).unwrap();
    let status: HotkeysStatus = serde_json::from_value((*slice_val.value).clone()).unwrap();
    assert_eq!(status.backend, HotkeyBackend::Native);
    assert!(!status.suspended);
    assert_eq!(
        status.statuses[&HotkeyAction::PlayPause],
        HotkeyStatus::Registered
    );
    assert_eq!(status.statuses[&HotkeyAction::Next], HotkeyStatus::Taken);
    assert_eq!(
        status.statuses[&HotkeyAction::Prev],
        HotkeyStatus::Unsupported
    );
    assert!(!status.statuses.contains_key(&HotkeyAction::Mute));

    let rpc_out = harness
        .app
        .dispatch("hotkeys.status", Value::Null)
        .await
        .unwrap();
    let rpc_status: HotkeysStatus = serde_json::from_value(rpc_out).unwrap();
    assert_eq!(rpc_status, status);

    harness.handle.apply(false, &bindings);
    assert!(harness.handle.status().statuses.is_empty());
}

#[tokio::test]
async fn wayland_backend_marks_all_configured_actions_unsupported() {
    let registrar = ScriptedRegistrar::with_backend(HotkeyBackend::Wayland);
    let harness = test_harness(registrar);
    harness.handle.apply(true, &GlobalHotkeys::default());

    let status = harness.handle.status();
    assert_eq!(status.backend, HotkeyBackend::Wayland);
    assert_eq!(
        status.statuses[&HotkeyAction::PlayPause],
        HotkeyStatus::Unsupported
    );
    assert_eq!(
        status.statuses[&HotkeyAction::VolumeDown],
        HotkeyStatus::Unsupported
    );
    assert!(!status.statuses.contains_key(&HotkeyAction::Like));

    let voice = harness
        .handle
        .set_voice_key(Some("Control+Shift+Space"))
        .unwrap();
    assert_eq!(voice, Some(HotkeyStatus::Unsupported));
}

#[tokio::test]
async fn suspend_rpc_pauses_bindings_and_validate_rpc_checks_chords() {
    let registrar = ScriptedRegistrar::native();
    let mut harness = test_harness(registrar.clone());
    harness.handle.apply(true, &GlobalHotkeys::default());
    registrar.take_ops();

    let out = harness
        .app
        .dispatch("hotkeys.set_suspended", json!({"suspended": true}))
        .await
        .unwrap();
    let suspended: HotkeysStatus = serde_json::from_value(out).unwrap();
    assert!(suspended.suspended);
    assert!(registrar.registered_ids().is_empty());

    harness.press("Control+Alt+Space");
    tokio::time::sleep(Duration::from_millis(30)).await;
    assert!(harness.actions.try_recv().is_err());

    let out = harness
        .app
        .dispatch("hotkeys.set_suspended", json!({"suspended": false}))
        .await
        .unwrap();
    let resumed: HotkeysStatus = serde_json::from_value(out).unwrap();
    assert!(!resumed.suspended);
    assert_eq!(registrar.registered_ids().len(), 8);

    harness.release("Control+Alt+Space");
    harness.press("Control+Alt+Space");
    let fired = tokio::time::timeout(Duration::from_secs(1), harness.actions.recv())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(fired, HotkeyAction::PlayPause);

    let ok: HotkeysValidation = serde_json::from_value(
        harness
            .app
            .dispatch(
                "hotkeys.validate",
                json!({"accelerator": "Super+Shift+KeyL"}),
            )
            .await
            .unwrap(),
    )
    .unwrap();
    assert!(ok.valid);
    assert_eq!(ok.accelerator.as_deref(), Some("Shift+Super+KeyL"));
    assert_eq!(ok.problem, None);

    let bad: HotkeysValidation = serde_json::from_value(
        harness
            .app
            .dispatch("hotkeys.validate", json!({"accelerator": "Control+KeyK"}))
            .await
            .unwrap(),
    )
    .unwrap();
    assert!(!bad.valid);
    assert_eq!(bad.problem, Some(ChordProblem::Reserved));
}

#[tokio::test]
async fn voice_key_emits_press_and_release_independently_of_global_hotkeys() {
    let registrar = ScriptedRegistrar::native();
    let harness = test_harness(registrar.clone());
    let mut voice_rx = harness.handle.voice_events();

    assert_eq!(
        harness.handle.set_voice_key(Some("KeyA")),
        Err(ChordProblem::NeedsModifier)
    );

    let status = harness
        .handle
        .set_voice_key(Some("Control+Shift+Space"))
        .unwrap();
    assert_eq!(status, Some(HotkeyStatus::Registered));
    assert_eq!(
        harness.handle.voice_status(),
        Some(HotkeyStatus::Registered)
    );

    harness.press("Control+Shift+Space");
    let event = tokio::time::timeout(Duration::from_secs(1), voice_rx.recv())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(event, VoiceKeyEvent::Pressed);

    harness.release("Control+Shift+Space");
    let event = tokio::time::timeout(Duration::from_secs(1), voice_rx.recv())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(event, VoiceKeyEvent::Released);

    harness.press("Control+Shift+Space");
    let _ = tokio::time::timeout(Duration::from_secs(1), voice_rx.recv())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(harness.handle.set_voice_key(None).unwrap(), None);
    let released = tokio::time::timeout(Duration::from_secs(1), voice_rx.recv())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(released, VoiceKeyEvent::Released);
}

#[tokio::test]
async fn voice_key_collision_with_action_reports_taken_without_clobbering() {
    let registrar = ScriptedRegistrar::native();
    let harness = test_harness(registrar.clone());
    harness.handle.apply(true, &GlobalHotkeys::default());
    registrar.take_ops();

    let status = harness
        .handle
        .set_voice_key(Some("Control+Alt+Space"))
        .unwrap();
    assert_eq!(status, Some(HotkeyStatus::Taken));
    assert!(registrar.take_ops().is_empty());

    assert_eq!(harness.handle.set_voice_key(None).unwrap(), None);
    assert!(registrar.take_ops().is_empty());
    assert!(
        registrar
            .registered_ids()
            .contains(&id("Control+Alt+Space"))
    );
}
