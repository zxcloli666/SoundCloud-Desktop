# scd-diag

Desktop-only diagnostics pieces paired with `sc-diag-app` (no Tauri dependency).

- `os_version()`: macOS `sw_vers -productVersion`, Windows `cmd /C ver` (`CREATE_NO_WINDOW`), Linux `/etc/os-release` `VERSION_ID`.
- `install_label(kind)` and `app_meta(version, install)`: builds `sc_diag_app::AppMeta` from `scd_updater::InstallKind`.
- `register(app)`: registers no-arg RPCs through `scd-opener`:
  - `diag.open_log_dir`: creates the log dir if missing, reveals `desktop.log` if present, else opens the log dir.
  - `diag.reveal_log`: ensures the log dir and `desktop.log` exist, then reveals `desktop.log`.
  - `diag.reveal_report`: reveals only the host-trusted path in `diag.info.lastSavedFile` via `OpenerHandle::reveal_trusted`; returns `no_report` if nothing was saved.
