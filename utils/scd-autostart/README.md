# scd-autostart

Desktop login autostart manager across macOS LaunchAgent, Windows HKCU Run registry, Linux XDG autostart `.desktop`, and Flatpak Background Portal: persists `start_minimized` and `portal_enabled` in `sc-store`, tracks `tray_available`, computes `starts_hidden()`, and exposes `autostart.state` and `autostart.*` RPCs. Does not hide windows, manage the tray (`scd-tray`), or depend on Tauri.

## Wire it

- Needs: `sc-app`, `sc-rpc`, `sc-store`.
- Ports: none.
- Module order: register after `Store::new`, before `scd-tray` (pass `autostart.set_tray_available` as tray's availability callback).

```rust
let autostart = scd_autostart::register(
    &mut builder,
    &store,
    scd_autostart::AutostartConfig::system(),
)?;
```

## Owns

- Slice: `autostart.state` (`AutostartState { enabled, startMinimized, trayAvailable }`; `startMinimized` is gated by `trayAvailable`).
- RPC methods (3): `autostart.get`, `autostart.set_enabled`, `autostart.set_minimized`.
- Store doc: `autostart` (v1, `{ start_minimized, portal_enabled }`).
- Legacy import: one-time import of `<data_dir>/autostart.json` when `autostart.json` is absent in the store root.
- Constants: `LOGIN_ARG = "--autostart"`, `USER_RESTART_ENV = "SOUNDCLOUD_DESKTOP_USER_RESTART"`.
- No families, events, streams, or routes.

## Runs on its own

No persistent background tasks or timers. Uses `spawn_blocking` for OS entry reads/writes; Flatpak Background Portal waits up to 120 s for user approval.

## Platforms

Desktop only (Windows, macOS, Linux); does not target Android or iOS.
- macOS: `~/Library/LaunchAgents/<app_id>.plist` (`RunAtLoad = true`).
- Windows: `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\<entry_name>` (checks `StartupApproved\Run` and removes legacy `"SoundCloud Desktop"` value).
- Linux: Flatpak uses `org.freedesktop.portal.Background::RequestBackground` over `zbus`; non-Flatpak writes `~/.config/autostart/<entry_name>.desktop` (prefers `APPIMAGE`).

## Test

```sh
cargo test -p scd-autostart
```
