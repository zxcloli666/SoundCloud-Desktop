# scd-badge

Desktop unread/mention badge driver implementing `sc_notify::Badge` for the macOS Dock tile, Windows taskbar overlay icon (`ITaskbarList3`), and Linux Unity `LauncherEntry` D-Bus signal, with duplicate-state filtering. Does not compute unread counts (`sc-chat-app`, `sc-notify`), register slices/RPCs, or depend on Tauri.

## Wire it

- Needs: `sc-app`, `sc-notify`.
- Ports implemented: `sc_notify::Badge` (`crates/sc-notify/src/badge.rs` in Core) on `BadgeHandle`.
- Module order: register before `sc-chat-app` (pass `Arc::new(badge.clone())` as `Badge`); on Windows call `badge.attach_window(hwnd)` once the main window exists. Call `badge.shutdown()` on exit.

```rust
let badge = scd_badge::register(&mut builder, scd_badge::BadgeConfig::system());
```

## Owns

- Linux D-Bus signal: `/com/canonical/unity/launcherentry/soundcloud`, interface `com.canonical.Unity.LauncherEntry`, signal `Update`.
- No slices, families, RPC methods, events, streams, routes, or `sc-store` docs.

## Runs on its own

- Linux only: spawns one Tokio task on `app.runtime()` listening to `watch::Receiver<BadgeState>` and emitting D-Bus `Update` signals; aborted on `shutdown()` or drop.
- macOS and Windows: no background tasks or timers.

## Platforms

Desktop only (Windows, macOS, Linux); does not target Android or iOS (other OSes use `NoopDriver`).
- macOS: sets `NSApplication::dockTile().setBadgeLabel(...)` on the main thread (via `on_main_thread` if needed).
- Windows: draws a 32x32 BGRA red badge with bitmap glyph and calls `ITaskbarList3::SetOverlayIcon` after `attach_window(hwnd)`.
- Linux: emits Unity `LauncherEntry` D-Bus signals targeting `application://<id>.desktop`.

## Test

```sh
cargo test -p scd-badge
```
