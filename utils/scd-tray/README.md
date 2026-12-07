# scd-tray

Desktop system tray icon, tooltip, unread dot, localized menu diffing (`MenuState` -> `TrayAction`), close-to-tray policy (`CloseDecision`), mini-player popover placement and saved coordinates (`mini_player.json`), native macOS/Windows custom tray-menu webview panels, and Windows taskbar thumbnail toolbar buttons. Does not own the main window or webviews (emits `TrayShellEvent` and `TrayAction` for the shell) and does not subscribe to player/settings slices itself (the host pushes `sync_menu`, `set_unread`, and `set_close_preference`).

## Wire it

- Needs: `sc-app`, `sc-i18n`, `sc-rpc`.
- Ports: defines `TrayDriver` (`utils/scd-tray/src/driver.rs`).
- Module order: register after `sc-settings`, `scd-settings`, `scd-autostart` (pass `on_availability`), `sc-app-icon`, `sc-player`, and `sc-library`. Attach native handles once windows exist (`attach_menu_window` on macOS/Windows, `attach_taskbar` on Windows) and call `tray.shutdown()` on exit.

```rust
let tray = scd_tray::register(
    &mut builder,
    scd_tray::TrayConfig::system(),
    move |action| { let _ = action; },
);
```

## Owns

- Slice: `tray.status` (`TrayStatus`).
- Events (3): `tray.popover` (`TrayAnchor`), `tray.close_prompt` (`()`), `tray.close_save_failed` (`CloseSaveFailedNotice`).
- RPC methods (10): `tray.status`, `tray.show_window`, `tray.toggle_popover`, `tray.hide_popover`, `tray.hide_menu`, `tray.open_route`, `tray.resize_menu`, `tray.quit`, `tray.start_drag`, `tray.report_dpr`.
- Broadcast channel (`TrayHandle::shell_events()`): `TrayShellEvent`.
- Direct JSON file (not `sc-store`): `<data_dir>/mini_player.json`.
- No families, streams, routes, or `sc-store` docs.

## Runs on its own

- Async event loop task on `app.runtime()` handling `RawTrayEvent`s.
- macOS/Windows: OS thread `scd-tray-events` pumping `TrayIconEvent` and `MenuEvent`.
- Windows: OS thread `scd-tray-win` running the Win32 message loop for the tray icon.
- Linux: `ksni` blocking service thread, 1500 ms startup watcher probe, and async D-Bus watcher task `watch_dbus` on `org.kde.StatusNotifierWatcher`.

## Platforms

Desktop only (Windows, macOS, Linux); does not target Android or iOS.
- macOS: `tray-icon` on main thread (`NSStatusItem`), custom `NSPanel` webview menu, supports `set_bar_title`.
- Windows: `tray-icon` on `scd-tray-win`, Win32 flyout webview menu, `ITaskbarList3` thumbnail buttons (`build.rs` embeds ComCtl v6 manifest on MSVC).
- Linux: `ksni` StatusNotifierItem (`disable_dbus_name` inside sandbox) with native D-Bus menu; no custom menu panel or taskbar toolbar.

## Test

```sh
cargo test -p scd-tray
```
