# scd-diag

Desktop diagnostics helpers paired with `sc-diag-app` (no Tauri dependency): detects the OS version string (`os_version()`), maps `scd_updater::InstallKind` to its label (`install_label()`), constructs `sc_diag_app::AppMeta` (`app_meta()`), and registers desktop log/report reveal RPCs routed through `scd-opener`. Does not write logs, queue errors, build diagnostic bundles, or own slices/docs (`sc-diag-app` owns those).

## Wire it

- Needs: `sc-app`, `sc-diag-app`, `sc-rpc`, `scd-opener`, `scd-updater`.
- Ports: none; RPC handlers look up `sc_diag_app::DiagHandle` and `scd_opener::OpenerHandle` from `app.state()`.
- Module order: register right after `sc_diag_app::register` (and after `scd_opener::register`).

```rust
let meta = scd_diag::app_meta(version, scd_diag::install_label(install_kind));
let diag = sc_diag_app::register(&mut builder, diag_config, diag_deps)?;
scd_diag::register(&mut builder);
```

## Owns

- RPC methods (3, all no-arg):
  - `diag.open_log_dir`: creates `diag.log_sink().dir()`, reveals `diag.log_sink().path()` if it exists, else opens the directory.
  - `diag.reveal_log`: ensures the log dir and log file exist, then reveals the log file via `OpenerHandle::reveal`.
  - `diag.reveal_report`: reads `diag.last_saved_file()` and reveals it via `OpenerHandle::reveal_trusted`; returns error `no_report` if none was saved.
- Helpers: `os_version()`, `install_label(InstallKind)` (`nsis`, `msi`, `portable`, `macApp`, `appImage`, `deb`, `rpm`, `aur`, `flatpak`, `source`), `app_meta(version, install)`.
- No slices, families, events, streams, routes, or `sc-store` docs.

## Runs on its own

None. Each RPC runs filesystem and opener calls inside `tokio::task::spawn_blocking`.

## Platforms

Desktop only (Windows, macOS, Linux); does not target Android or iOS.
- macOS: `sw_vers -productVersion`.
- Windows: `cmd /C ver` with `CREATE_NO_WINDOW`.
- Linux/other: reads `VERSION_ID=` from `/etc/os-release`.

## Test

```sh
cargo test -p scd-diag
```
