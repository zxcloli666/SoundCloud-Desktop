# scd-first-run

Native first-run setup dialogs rendered with `scd-paint`, `scd-surface`, and `scd-native-ui::dialog` across all 7 locales: macOS "Move to Applications" (DMG, `~/Downloads`, and App Translocation detection, copy, quarantine removal, admin fallback, relaunch, and DMG eject), Linux AppImage desktop integration (`soundcloud-desktop.desktop` and icon install plus automatic `Exec=` refresh when the AppImage moves), and `first-run.json` opt-out preferences. Does not touch `sc-store` or depend on Tauri.

## Wire it

- Needs: `sc-i18n`, `scd-native-ui`, `scd-paint`, `scd-surface` (`tao` on macOS/Linux).
- Ports: none.
- Call order in `shell/native/src/bin/soundcloud-desktop.rs`:
  - macOS: call `maybe_run_macos_move(&setup.data_dir, &args)` after diagnostics boot and before `setup.acquire_instance(&args)`; return immediately on `FirstRunOutcome::ExitForRelaunch` so the relaunched `/Applications` bundle acquires the lock.
  - Linux: call `maybe_run_appimage_integration(&setup.data_dir)` right after `setup.acquire_instance(&args)` succeeds.

```rust
#[cfg(target_os = "macos")]
if scd_first_run::maybe_run_macos_move(&setup.data_dir, &args)
    == scd_first_run::FirstRunOutcome::ExitForRelaunch
{
    return;
}

#[cfg(target_os = "linux")]
scd_first_run::maybe_run_appimage_integration(&setup.data_dir);
```

## Owns

- Direct JSON file (not `sc-store`): `<data_dir>/first-run.json` (`FirstRunPrefs { skipMoveToApplications, skipAppimageIntegration }`, written atomically).
- macOS bundle install target: `/Applications/soundcloud-desktop.app` (strips `com.apple.quarantine`, falls back to `osascript` admin copy when `/Applications` is not writable, relaunches with non-PSN args, and ejects source DMG via `hdiutil`).
- Linux desktop artifacts: `$XDG_DATA_HOME/applications/soundcloud-desktop.desktop` (defaults to `~/.local/share/applications/`) with `x-scheme-handler/sc` and `$XDG_DATA_HOME/icons/hicolor/256x256/apps/soundcloud-desktop.png`.
- Localized strings in `utils/scd-first-run/locales/*.json` (en, ru, tr, ko, pt, es, fr) and scene builders `build_mac_move_scene` / `build_appimage_scene`.
- No `sc-app` slices, RPCs, events, streams, routes, or `sc-store` docs.

## Runs on its own

No persistent background tasks or timers. Spawns a short-lived worker thread during the macOS bundle copy so the native progress bar stays responsive.

## Platforms

Desktop only; does not target Android or iOS.
- macOS: detects `/Volumes/*` DMG mounts, `~/Downloads`, and Gatekeeper App Translocation (`SecTranslocateIsTranslocatedURL`), shows the native move modal, and relaunches from `/Applications`.
- Linux: active only when `APPIMAGE` is set; prompts once to register the AppImage in the app menu or refreshes `Exec=` silently if the `.desktop` entry already exists and the AppImage moved.
- Windows: compiles pure cross-platform scene, prefs, detection, and i18n modules for tests and golden renders.

## Test

```sh
cargo test -p scd-first-run
cargo run -p scd-first-run --example render_first_run_goldens -- <out_dir> <mockups_dir>
```

`<mockups_dir>` holds the HTML mockup screenshots the contact sheet puts next to each render.
