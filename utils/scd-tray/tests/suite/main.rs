#[path = "../common/mod.rs"]
mod common;

mod app_and_driver;
mod clicks_and_rpc;
mod close_prompt;
mod menu;
mod menu_diff;
mod menu_placement;
mod native_menu;
mod popover;
#[cfg(not(target_os = "windows"))]
mod taskbar_noop;
