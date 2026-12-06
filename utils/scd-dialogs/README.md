# scd-dialogs

Desktop native file and folder picker implementing `sc_app::FilePicker` over `rfd` (`xdg-portal`, `wayland`): supports open-file, open-files, open-folder, open-folders, and save-file dialogs, enforces single-dialog concurrency (`PickError::Busy`), sanitizes filter extensions, drops filters on folder pickers, and appends the first filter extension on save if missing. Does not register slices/RPCs, read or write user files, or depend on Tauri.

## Wire it

- Needs: `sc-app`.
- Ports implemented: `sc_app::FilePicker` (`crates/sc-app/src/picker.rs` in Core) on `NativePicker`.
- Module order: construct `Arc::new(NativePicker::new(config))` before `App::builder(...)` and pass it into `sc_app::Ports::picker`. On macOS, wire `DialogsConfig.window` (`WindowRunner` providing a live `RawParent` on the main thread).

```rust
use std::sync::Arc;

let picker = Arc::new(scd_dialogs::NativePicker::new(scd_dialogs::DialogsConfig::default()));
```

## Owns

- Helpers: `NativePicker`, `DialogsConfig`, `RawParent::from_window`, `WindowRunner`, `DialogRunner`.
- No slices, families, RPC methods, events, streams, routes, or `sc-store` docs.

## Runs on its own

None. Parent-window resolution (Linux/Windows) and main-thread dialog startup (macOS) each time out after 5 s.

## Platforms

Desktop only (Windows, macOS, Linux); does not target Android or iOS (other OSes return `PickError::Unavailable`).
- macOS: requires `DialogsConfig.window` and a live `RawParent` on the main thread; returns `PickError::Unavailable` without them.
- Windows: resolves optional `RawParent` (proceeds unparented if `None`) and runs `rfd::AsyncFileDialog`.
- Linux: requires `DISPLAY`, `WAYLAND_DISPLAY`, or `DBUS_SESSION_BUS_ADDRESS`; uses `rfd` with `xdg-portal` and `wayland` support.

## Test

```sh
cargo test -p scd-dialogs
```
