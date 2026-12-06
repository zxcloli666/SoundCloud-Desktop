# scd-media-keys

Desktop OS Now Playing metadata and media key bridge over `souvlaki`, synced with `sc-player` (`player.now`, `player.queue`, `player.deck`): supports local track cover `file://` URLs, an optional `HeadsetHook` interceptor (used by `scd-voice-agent`), and emits `MediaShellEvent::{Raise, Quit}`. Does not register slices, RPCs, events, routes, or store docs, and does not handle global keyboard hotkeys (`scd-hotkeys`) or window management.

## Wire it

- Needs: `sc-app`, `sc-model`, `sc-player`.
- Ports: defines `MediaKeysDriver` (`utils/scd-media-keys/src/driver.rs`) and `HeadsetHook` (`utils/scd-media-keys/src/headset.rs`).
- Module order: register after `sc_player::bind` and `sc-local` (pass `local.cover_path` via `with_local_covers`) and before `scd-voice-agent` (which installs its `HeadsetHook` via `set_headset`). On Windows call `media_keys.attach_window(hwnd)` once the main window exists; call `shutdown()` on exit.

```rust
let media_keys = scd_media_keys::register(
    &mut builder,
    scd_media_keys::MediaKeysConfig::system(),
    player.clone(),
);
```

## Owns

- Broadcast channel (`MediaKeysHandle::shell_events()`): `MediaShellEvent::{Raise, Quit}` (capacity 16).
- Constants: `DISPLAY_NAME = "SoundCloud Desktop"`, `MPRIS_BUS_SUFFIX = "soundcloud_desktop"`, `SEEK_STEP_SECS = 10.0`.
- No slices, families, RPC methods, `sc-app` events, streams, routes, or `sc-store` docs.

## Runs on its own

- Async session task `session::run` on `app.runtime()` (unless `Disabled`): subscribes to `player.subscribe()` and `app.store().bus()`.
- Linux MPRIS position sync timer: 2 s interval (`POSITION_SYNC_INTERVAL`), armed only while playing on Linux.
- Windows only: OS worker thread `scd-media-keys` owning SMTC `MediaControls`.

## Platforms

Desktop only (Windows, macOS, Linux); does not target Android or iOS (other OSes use `NoopDriver`).
- macOS: `MPNowPlayingInfoCenter`/`MPRemoteCommandCenter`; requires main thread (`on_main_thread` dispatcher, else `NoopDriver`).
- Windows: SMTC on `scd-media-keys` thread; waits for `attach_window(hwnd)`.
- Linux: MPRIS over session D-Bus (`soundcloud_desktop`) with 2 s periodic position sync.

## Test

```sh
cargo test -p scd-media-keys
```
