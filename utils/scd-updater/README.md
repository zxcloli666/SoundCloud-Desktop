# scd-updater

Desktop release checker and installer: fetches signed manifests (`latest.json` plus mirror) and RU/EN GitHub release notes over `sc-net`, verifies minisign signatures, downloads updates with stall detection and cancellation, installs per `InstallKind` (NSIS, MSI, macOS `.app`, Linux AppImage) or builds manual update instructions (Portable, Deb, Rpm, Aur, Flatpak, Source), and plans relaunch. Does not exit the app itself (the host watches `handle.ready()` and calls `handle.relaunch()`).

## Wire it

- Needs: `sc-app`, `sc-net`, `sc-rpc`, `sc-settings`. Optional Cargo feature: `testing` (minisign test helpers).
- Ports: defines `Runner` (`utils/scd-updater/src/install/mod.rs`, default `SystemRunner`).
- Module order: register after `sc-net` and `sc-settings` (and before `scd-diag` if passing `updater.install_kind()`). Call `updater.shutdown()` on exit.

```rust
let updater = scd_updater::register(
    &mut builder,
    scd_updater::UpdaterConfig::system(pubkey),
    net.clone(),
    settings.clone(),
);
```

## Owns

- Slice: `updater.status` (`UpdaterStatus`).
- RPC methods (4): `updater.check`, `updater.install`, `updater.cancel`, `updater.dismiss`.
- Staging dir: `<cache_dir>/updater/update-*.part` (swept on register, plus Windows temp installers for NSIS/MSI).
- No families, events, streams, routes, or `sc-store` docs.

## Runs on its own

- Periodic check task (`tokio::time::interval`, default 6 h `CHECK_EVERY`, fires once on start then every 6 h; stopped by `UpdaterHandle::shutdown()`).
- On-demand check/download/install tasks (20 s check timeout, 8 s direct release timeout, 30 s read timeout, 25 s stall timeout, 1 GiB max download, progress throttled to 512 KiB / 1 s).

## Platforms

Desktop only (Windows, macOS, Linux); does not target Android or iOS.
- Windows: detects `Nsis`, `Msi`, `Portable`; launches staged `.exe`/`.msi` via `ShellExecuteW`.
- macOS: detects `MacApp` / `Source`; extracts `.tar.gz` and swaps `.app` atomically via `renamex_np(..., RENAME_SWAP)` with JXA/AppleScript privilege fallback.
- Linux: detects `Flatpak` (User/System), `AppImage`, `Deb`, `Rpm`, `Aur`, `Source`; self-updates `AppImage` atomically.

## Test

```sh
cargo test -p scd-updater
```
