# scd-tray

Desktop system tray icon, tooltip, unread dot, localized menu diffing (`MenuState` -> `TrayAction`), close-to-tray policy (`CloseDecision`), shared tray anchor placement helpers (`anchored`, `fit`), native macOS/Windows custom tray menu panels rendered with `scd-paint`/`scd-surface`, and Windows taskbar thumbnail toolbar buttons. Does not own the main window (emits `TrayShellEvent` and `TrayAction` for the shell) and builds the native menu model in-process from `sc_app::Store`.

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
- Events (2): `tray.close_prompt` (`()`), `tray.close_save_failed` (`CloseSaveFailedNotice`).
- RPC methods (5): `tray.status`, `tray.show_window`, `tray.hide_window`, `tray.dismiss_close_prompt`, `tray.close_prompt_choose`.
- Broadcast channel (`TrayHandle::shell_events()`): `TrayShellEvent`.
- No families, streams, routes, or `sc-store` docs.

## Runs on its own

- Async event loop task on `app.runtime()` handling `RawTrayEvent`s.
- macOS/Windows: OS thread `scd-tray-events` pumping `TrayIconEvent` and `MenuEvent`.
- Windows: OS thread `scd-tray-win` running the Win32 message loop for the tray icon.
- Linux: `ksni` blocking service thread, 1500 ms startup watcher probe, and async D-Bus watcher task `watch_dbus` on `org.kde.StatusNotifierWatcher`.

## Platforms

Desktop only (Windows, macOS, Linux); does not target Android or iOS.
- macOS: `tray-icon` on main thread (`NSStatusItem`), custom `NSPanel` native menu, supports `set_bar_title`.
- Windows: `tray-icon` on `scd-tray-win`, Win32 flyout native menu, `ITaskbarList3` thumbnail buttons (`build.rs` embeds ComCtl v6 manifest on MSVC).
- Linux: `ksni` StatusNotifierItem (`disable_dbus_name` inside sandbox) with native D-Bus menu; no custom menu panel or taskbar toolbar.

## Test

```sh
cargo test -p scd-tray
```
