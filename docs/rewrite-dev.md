# Rewrite: running the bridge

- `cargo run -p scd-host --bin scd-host-dev` prints `http://127.0.0.1:<port>/#t=<token>` and serves until Ctrl-C. Open it in a browser. Window buttons answer with a `port` error there.
- The dev bins never touch the real app data: they start on a fresh temp dir and print its path. `-- --data-dir <path>` runs on a given dir instead (cache in `<path>/cache`); put an old `sc-settings.json` or `sc-auth.json` there to test the import. The production `soundcloud-desktop` binary uses the real `com.soundcloud.desktop` dirs.
- `cargo run -p scd-shell-native --bin scd-native-dev` opens the same page in the native tao + wry shell on a temp data dir; `cargo run -p scd-shell-native --bin soundcloud-desktop` runs the installed shell.
- Each `#t=<token>` URL is one-time and expires after 2 minutes; after login the session stays in an HttpOnly cookie.
- Both serve `ui/dist` (build it with `pnpm build` in `ui/`). With `SCD_DEV_UI=http://127.0.0.1:1420` they proxy everything except `/auth`, `/rpc`, `/ws`, `/m/` to the Vite dev server (`pnpm dev` in `ui/`), HMR socket included. The CSP then allows inline scripts for the React refresh preamble.
- Media and files come from module routes: `GET /m/<prefix>/<path>` with the session cookie, `Range` supported (Core `docs/rpc.md`, section Routes). Covers: `/m/img/<payload>`.
- `pnpm gen` in `ui/` rewrites `ui/src/core/gen/rpc.ts` from the Rust schema. CI fails when it is stale.
- Core comes from the `rewrite` branch of SoundCloud-Core. For local work on both, add an untracked `[patch."https://github.com/zxcloli666/SoundCloud-Core"]` section pointing at `../Core`.
- `/ws` also carries binary streams. Text `{"type":"listen","streams":[..]}` answers `{"type":"streams","ids":{name:id}}`, `unlisten` drops them, closing the socket drops all. A binary frame is one id byte (1..255, per socket) plus the payload. `player.spectrum`: 64 `f32` little endian (256 bytes), about 30 a second; the analyser runs only while a socket listens. Unknown names and names the socket scope may not see are left out of `ids`.
- The window focus gain refreshes the output list in the host (`output.list`), like the old audio device card did on `window` focus.

## Installer and Linux metadata

- Packaging CLI (`installer/package/`, crate `scd-package`): builds `.app`/`.app.tar.gz`/styled DMG on macOS, `.deb`/`.rpm`/AppImage on Linux, `setup.exe`/WiX MSI on Windows, fetches Microsoft's Evergreen `MicrosoftEdgeWebview2Setup.exe`, renders AppStream metainfo (native and Flatpak IDs), signs updater artifacts with `minisign`, and generates verified tag-pinned `latest.json`.
- Windows setup (`installer/windows/`, crate `scd-installer-windows`): build `soundcloud-desktop.exe` (`-p scd-shell-native --bin soundcloud-desktop`) and `soundcloud-uninstall.exe` (`-p scd-installer-windows --bin soundcloud-uninstall`), copy them into a staging directory as `soundcloud-desktop.exe` and `uninstall.exe`, and build `soundcloud-setup.exe` with `SCD_SETUP_PAYLOAD_DIR=<staging_dir>` (and optional `SCD_SETUP_VERSION=<ver>`): `cargo build --release --locked -p scd-installer-windows --bin soundcloud-setup`. `build.rs` packs the directory into an embedded zstd tar archive.
- Linux AppStream metadata (`installer/linux/com.soundcloud.desktop.metainfo.xml`): references the 4 PNG screenshots in `installer/linux/screenshots/` (`screenshot-home.png`, `screenshot-search.png`, `screenshot-library.png`, `screenshot-settings.png`) at `https://github.com/zxcloli666/SoundCloud-Desktop/releases/download/<version>/screenshot-<name>.png`. Release packaging must upload those 4 PNG files alongside the GitHub release assets for `<version>`.

## Soak runs

- `node scripts/soak/run.mjs <mode> [options]` runs a real build against a stub API with a temp data dir and samples CPU, memory and WebView processes. Results go to `target/soak` unless `--out-dir` is given.
- Modes: `active` (the preview binary in headless Brave, `--preview-bin`), `tray` and `idle` (the native shell, `--shell-bin`, hidden to tray or left idle), `miniplayer` (the native shell with the main window hidden and the mini-player open: renders per second, damage area, renders while paused; `--mini-mode game|normal`, `--mini-look compact|full`, `--pause <sec>`), `analyze` (charts from a CSV) and `diff-heaps`.
- Example: `node scripts/soak/run.mjs miniplayer --shell-bin target/debug/scd-native-dev --duration 600 --pause 60`.
