# scd-notify

Desktop OS notification delivery implementing `sc_notify::Notifier` across macOS `UNUserNotificationCenter`, Windows WinRT toast notifications, and Linux `org.freedesktop.Notifications` D-Bus, with sound presets, replacement/grouping, and click callbacks. Does not decide when alerts fire (`sc-notify`, `sc-library`, `sc-chat-app`), register slices/RPCs, or depend on Tauri.

## Wire it

- Needs: `sc-app`, `sc-notify`.
- Ports implemented: `sc_notify::Notifier` (`crates/sc-notify/src/notifier.rs` in Core) on `NotifyHandle`.
- Module order: register before `sc-library`, `sc-import`, `sc-pay`, and `sc-chat-app` (pass `Arc::new(notify.clone())` as `Arc<dyn Notifier>`). Call `notify.shutdown()` on exit.

```rust
let notify = scd_notify::register(&mut builder, scd_notify::NotifyConfig::system());
```

## Owns

- Trait `NotifyDriver` (`utils/scd-notify/src/driver.rs`) for custom/test drivers.
- No slices, families, RPC methods, events, streams, routes, or `sc-store` docs.

## Runs on its own

- Linux only: spawns Tokio task `linux::run_loop` on `app.runtime()` connected to session D-Bus `org.freedesktop.Notifications`, listening to `ActionInvoked` and `NotificationClosed` signals until `shutdown()`.
- macOS and Windows: no background tasks or timers (click callbacks fire from OS delegates/COM handlers).

## Platforms

Desktop only (Windows, macOS, Linux); does not target Android or iOS.
- macOS: `UNUserNotificationCenter` + `ScdNotifyDelegate` (requires `.app` bundle, tracks up to 256 ids, sound `"Tink"`).
- Windows: WinRT `ToastNotificationManager` + Toast XML (tracks up to 64 active toasts).
- Linux: `zbus` session D-Bus `org.freedesktop.Notifications` with markup escaping and `desktop-entry` resolution (`FLATPAK_ID` -> `GIO_LAUNCHED_DESKTOP_FILE` -> `package`).

## Test

```sh
cargo test -p scd-notify
```
