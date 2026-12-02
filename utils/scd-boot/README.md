# scd-boot

Desktop boot, render mode, Linux GPU/FD care, WebView cache wipe, unified restart, and zoom math (no Tauri dependency).

- `env`: `SavedEnv` captures true original OS values once per key before early env mutations, restores them via `restore_all()` or directly onto a child `Command` via `apply_to_command()`.
- `render_mode`: reads/writes `<data_dir>/render_mode.json` (`{"softwareRendering": bool}`) atomically, applies Windows WebView2 or Linux WebKitGTK software-rendering env vars before launch, publishes `render_mode.state`.
- `linux`: pre-launch Wayland/NVIDIA/safe-render GPU env workarounds, `RLIMIT_NOFILE` raise capped at `min(hard, 65536)` (never lowering an existing soft limit), `[GPU]` render env log line, and 15 s `/proc/self/fd` monitor returning an `AbortHandle`.
- `webview_data`: synchronously renames WebView cache targets to `.trash-<pid>`, collects matching `.trash-*` leftovers, and removes them on background thread `"webview-data-wipe"` (called only while holding `instance.lock`).
- `restart`: filters `--autostart`, `--safe-render`, and `sc://` args, resolves `APPIMAGE` on Linux or `current_exe()`, spawns detached with restored `SavedEnv` and `SOUNDCLOUD_DESKTOP_USER_RESTART=1`.
- `zoom`: main window `uiScale` + DPR compensation and popover `scale / dpr` zoom math.
- RPCs: `render_mode.get`, `render_mode.set`, `render_mode.restart`, `app.restart`, `window.report_dpr`.
