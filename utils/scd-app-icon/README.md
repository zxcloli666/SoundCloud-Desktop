# scd-app-icon

Desktop OS drivers implementing `sc_app_icon::AppIconDriver` to change or reset the app icon across the macOS Dock, Windows taskbar/window/shortcuts, and Linux hicolor icon theme. Does not own presets, icon persistence, slices, or RPCs (`sc-app-icon` owns those) and does not depend on Tauri.

## Wire it

- Needs: `sc-app-icon`.
- Ports implemented: `sc_app_icon::AppIconDriver` (`crates/sc-app-icon/src/driver.rs` in Core) on `SystemDriver` (`allows_custom() -> true`).
- Module order: build `AppIconConfig::system().build(data_dir)` right after `sc-settings`, pass `drivers.driver` into `sc_app_icon::register`, and call `drivers.window.as_ref().map(|w| w.attach_window(hwnd))` once the Windows HWND exists.

```rust
let drivers = scd_app_icon::AppIconConfig::system().build(data_dir.clone());
let app_icon = sc_app_icon::register(&mut builder, sc_app_icon::Deps {
    settings: settings.clone(),
    driver: drivers.driver,
});
```

## Owns

- Files written:
  - Windows: `<data_dir>/app-icon-<12-hex-sha256>.ico` (multi-size 16..256 px) and `.lnk` shortcut icon updates on Desktop, taskbar pins, and Start Menu Programs.
  - Linux: `<xdg_data_dir>/icons/hicolor/{32,64,128,256,512}x{size}/apps/soundcloud-desktop.png`.
- No slices, families, RPC methods, events, streams, routes, or `sc-store` docs.

## Runs on its own

None. Windows main-thread `WM_SETICON` dispatch blocks up to 5 s (`DISPATCH_TIMEOUT`) on the caller's thread.

## Platforms

Desktop only (Windows, macOS, Linux); does not target Android or iOS (unsupported OSes use a no-op driver).
- macOS: scales into 412x412 centered on a 512x512 canvas and calls `NSApplication::setApplicationIconImage` via `on_main_thread` if off the main thread.
- Windows: sends `WM_SETICON` (`ICON_BIG`/`ICON_SMALL`) and repoints `.lnk` shortcuts via COM `IShellLinkW` + `SHChangeNotify`.
- Linux: writes hicolor PNGs; no-op inside Flatpak (`/.flatpak-info` or `FLATPAK_ID`) unless `with_xdg_data_dir` is set.

## Test

```sh
cargo test -p scd-app-icon
```
