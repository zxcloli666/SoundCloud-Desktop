use crate::common;

use std::time::Duration;

use common::{ScriptedRegistrar, test_harness};
use scd_hotkeys::{
    DEFAULT_MINI_PLAYER_CLICK_THROUGH, GlobalHotkeys, HotkeyAction, parse_accelerator,
};

fn id(accelerator: &str) -> u32 {
    parse_accelerator(accelerator).unwrap().id()
}

#[tokio::test]
async fn forced_actions_work_while_global_hotkeys_disabled() {
    let registrar = ScriptedRegistrar::native();
    let mut harness = test_harness(registrar.clone());
    harness.handle.apply(false, &GlobalHotkeys::default());
    assert!(registrar.registered_ids().is_empty());

    harness
        .handle
        .set_forced_actions(&[HotkeyAction::MiniPlayerClickThrough]);
    assert_eq!(
        registrar.registered_ids(),
        vec![id(DEFAULT_MINI_PLAYER_CLICK_THROUGH)]
    );
    harness.press(DEFAULT_MINI_PLAYER_CLICK_THROUGH);
    let fired = tokio::time::timeout(Duration::from_secs(1), harness.actions.recv())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(fired, HotkeyAction::MiniPlayerClickThrough);

    harness.handle.set_forced_actions(&[]);
    assert!(registrar.registered_ids().is_empty());
    assert!(harness.handle.status().statuses.is_empty());
}
