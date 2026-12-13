use crate::common;

use common::{ScriptedRegistrar, test_harness};
use scd_hotkeys::{ChordProblem, GlobalHotkeys, HotkeyAction, HotkeysValidation};
use serde_json::json;

#[tokio::test]
async fn validate_rpc_accepts_dom_chords_and_detects_duplicates() {
    let harness = test_harness(ScriptedRegistrar::native());
    harness.handle.apply(true, &GlobalHotkeys::default());

    let dom: HotkeysValidation = serde_json::from_value(
        harness
            .app
            .dispatch(
                "hotkeys.validate",
                json!({"code": "KeyA", "ctrl": true, "alt": true}),
            )
            .await
            .unwrap(),
    )
    .unwrap();
    assert!(dom.valid);
    assert_eq!(dom.accelerator.as_deref(), Some("Control+Alt+KeyA"));
    assert_eq!(dom.problem, None);

    let dup: HotkeysValidation = serde_json::from_value(
        harness
            .app
            .dispatch(
                "hotkeys.validate",
                json!({
                    "code": "Space",
                    "ctrl": true,
                    "alt": true,
                    "excludeAction": "next"
                }),
            )
            .await
            .unwrap(),
    )
    .unwrap();
    assert!(!dup.valid);
    assert_eq!(dup.problem, Some(ChordProblem::Duplicate));
    assert_eq!(dup.duplicate_action, Some(HotkeyAction::PlayPause));

    let same_slot: HotkeysValidation = serde_json::from_value(
        harness
            .app
            .dispatch(
                "hotkeys.validate",
                json!({
                    "code": "Space",
                    "ctrl": true,
                    "alt": true,
                    "excludeAction": "playPause"
                }),
            )
            .await
            .unwrap(),
    )
    .unwrap();
    assert!(same_slot.valid);
    assert_eq!(same_slot.duplicate_action, None);

    let is_default = harness.handle.status().is_default;
    assert!(is_default);
    let modified = GlobalHotkeys {
        like: "Control+Alt+KeyL".to_owned(),
        ..Default::default()
    };
    harness.handle.apply(true, &modified);
    assert!(!harness.handle.status().is_default);
}
