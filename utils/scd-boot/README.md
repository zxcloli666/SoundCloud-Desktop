# scd-boot

Desktop early-boot and shell support (no Tauri dependency): original environment snapshot/restore (`SavedEnv`), software-rendering flag persistence and pre-launch WebView2/WebKitGTK env setup, Linux GPU/Wayland/NVIDIA workarounds and `RLIMIT_NOFILE` raise, `/proc/self/fd` monitor, crash-safe WebView cache trash-rename and wipe, detached relaunch planner, UI scale/DPR zoom math, `render_mode.state` slice, and restart/DPR RPCs. Does not acquire `instance.lock` (`scd-instance`) or exit the process directly (`render_mode.restart` and `app.restart` emit `ShellCommand::Restart` for the shell).

## Wire it

- Needs: `sc-app`, `sc-rpc`, `scd-autostart`.
- Ports: none (shell listens to `BootHandle::shell_commands()`).
- Module order: call `BootState::init_early(args)` and `boot.apply_render_mode(&data_dir)` at process start before logging/WebView init; call `boot.log_deferred()` after logging init; call `scd_boot::register(&mut builder, boot, callback)` right after `scd-settings` (callback lightens desktop settings when software rendering is turned on). Optionally start `scd_boot::linux::start_fd_monitor(runtime)`.

```rust
let mut boot = scd_boot::BootState::init_early(args);
boot.apply_render_mode(&data_dir);
let handle = scd_boot::register(&mut builder, boot, None);
let fd_monitor = scd_boot::linux::start_fd_monitor(builder.runtime());
```

## Owns

- Slice: `render_mode.state` (`RenderModeState { supported, softwareRendering, safeRender, restartRequired }`).
- RPC methods (5): `render_mode.get`, `render_mode.set` (returns error `unsupported` on macOS), `render_mode.restart`, `app.restart`, `window.report_dpr`.
- Direct JSON file (not `sc-store`): `<data_dir>/render_mode.json` (`{"softwareRendering": bool}`).
- Broadcast channel (`BootHandle::shell_commands()`): `ShellCommand::{Restart, MainDpr(f64)}`.
- Helpers: `SavedEnv` (`restore_all`, `apply_to_command`), `webview_data::wipe_before_launch` / `wipe_targets` (renames `<name>` to `<name>.trash-<pid>` and deletes `<name>.trash-*` on background thread; caller must hold `instance.lock`), `restart::filter_args` (skips `argv[0]`, `--autostart`, `--safe-render`, and case-insensitive `sc://`), `zoom::main_zoom` and `popover_zoom`.
- No families, `sc-app` events, streams, routes, or `sc-store` docs.

## Runs on its own

- Linux FD monitor (`linux::start_fd_monitor`, returns `Option<AbortHandle>`, `None` off Linux): polls `/proc/self/fd` every 15 s via `spawn_blocking`, logs high-water marks >= 256, warns >= 70%, errors >= 85%.
- On-demand OS thread `webview-data-wipe`: spawned by `webview_data::wipe_targets` to delete `.trash-*` WebView cache directories in the background.

## Platforms

Desktop only (Windows, macOS, Linux); does not target Android or iOS.
- Windows: `render_mode::SUPPORTED = true`; appends `--disable-gpu` to `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS`; wipes `<cache_dir>/EBWebView`.
- Linux: `render_mode::SUPPORTED = true`; `--safe-render` and Wayland/NVIDIA WebKitGTK env workarounds; raises `RLIMIT_NOFILE` soft limit up to `min(hard, 65536)`; relaunch prefers `APPIMAGE`; wipes 19 WebKitGTK entries under `app_local_data_dir`.
- macOS: `render_mode::SUPPORTED = false`; wipes 5 cache entries plus `~/Library/WebKit/<app_id>` and `~/Library/HTTPStorages/<app_id>`.

## Test

```sh
cargo test -p scd-boot
```
