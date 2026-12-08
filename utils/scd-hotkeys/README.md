# scd-hotkeys

Desktop global keyboard shortcut manager: parses, validates, and canonicalizes accelerators (`Control|Alt|Shift|Super` + Web `KeyboardEvent.code`), registers/unregisters 12 `HotkeyAction`s (9 playback + 3 mini-player) plus an optional voice push-to-talk key (`VoiceKeyEvent::{Pressed, Released}`), supports forced registration (`set_forced_actions`) and temporary suspension while recording bindings, and publishes `hotkeys.status` and `hotkeys.*` RPCs. Does not persist bindings (`scd-settings` owns them; caller calls `handle.apply(enabled, &bindings)`), run playback actions directly, or support Wayland global shortcuts (reports `HotkeyBackend::Wayland`).

## Wire it

- Needs: `sc-app`, `sc-rpc`.
- Ports: defines `Registrar` (`utils/scd-hotkeys/src/registrar.rs`); macOS requires `HotkeysConfig::on_main_thread`.
- Module order: register after `sc-player` and `sc-library` (so `on_action` can drive them), before `scd-voice-agent` (which binds its push-to-talk key via `set_voice_key` and `voice_events()`). Call `hotkeys.shutdown()` on exit.

```rust
let hotkeys = scd_hotkeys::register(
    &mut builder,
    scd_hotkeys::HotkeysConfig::system(),
    move |action| { let _ = action; },
);
```

## Owns

- Slice: `hotkeys.status` (`HotkeysStatus { backend, suspended, statuses }` for `playPause`, `next`, `prev`, `volumeUp`, `volumeDown`, `mute`, `like`, `seekForward`, `seekBack`, `miniPlayerToggle`, `miniPlayerMode`, `miniPlayerClickThrough`).
- RPC methods (3): `hotkeys.status`, `hotkeys.set_suspended`, `hotkeys.validate`.
- Broadcast channel (`HotkeysHandle::voice_events()`): `VoiceKeyEvent::{Pressed, Released}` (capacity 32).
- No families, `sc-app` events, streams, routes, or `sc-store` docs.

## Runs on its own

- Event pump OS thread `scd-hotkeys-events` (when `backend == Native`): polls `GlobalHotKeyEvent::receiver()` every 100 ms.
- Event dispatch Tokio task on `app.runtime()` forwarding events to `on_action` and `voice_events()`.
- Windows only: OS thread `scd-hotkeys-win` pumping Win32 `GetMessageW` / `WM_HOTKEY`. All threads/tasks stop on `shutdown()` or drop.

## Platforms

Desktop only (Windows, macOS, Linux); does not target Android or iOS.
- macOS: requires `on_main_thread` dispatcher (otherwise reports `HotkeyBackend::Unavailable`).
- Windows: runs a dedicated Win32 message-loop thread (`scd-hotkeys-win`), no `main_thread` needed.
- Linux: uses X11 `GlobalHotKeyManager`; reports `HotkeyBackend::Wayland` when `WAYLAND_DISPLAY` or `XDG_SESSION_TYPE=wayland` is set, and `Unavailable` if `DISPLAY` is unset.

## Test

```sh
cargo test -p scd-hotkeys
```
