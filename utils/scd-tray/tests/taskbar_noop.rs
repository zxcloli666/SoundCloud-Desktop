#![cfg(not(target_os = "windows"))]

mod common;

use common::{ScriptedDriver, test_harness};
use sc_i18n::Lang;
use scd_tray::MenuState;

#[tokio::test]
async fn tray_attach_taskbar_is_a_safe_noop_across_sync_menu_and_shutdown() {
    let driver = ScriptedDriver::native();
    let mut harness = test_harness(driver);

    harness.handle.attach_taskbar(0x1234);
    harness.handle.sync_menu(MenuState {
        lang: Lang::En,
        has_track: true,
        playing: true,
        ..MenuState::default()
    });
    harness.handle.sync_menu(MenuState {
        lang: Lang::Ru,
        has_track: true,
        playing: false,
        ..MenuState::default()
    });
    harness.handle.sync_menu(MenuState::default());
    harness.handle.shutdown();

    assert!(harness.actions.try_recv().is_err());
}
