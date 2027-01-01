# Technical guide

Developer reference for SoundCloud Desktop: stack, local setup, build, checks, packaging, and soak profiling. See [crates.md](crates.md) for the full workspace crate list.

## Stack

| Layer | Technology |
|---|---|
| Native shell | Rust (`tao`, `wry`), `shell/native/` |
| Frontend UI | React 19, Vite 8, TypeScript (`ui/`) |
| State and host | Rust slices (`SoundCloud-Core`, `host/`) over loopback HTTP + WebSocket |
| Audio | `rodio`, `symphonia`, `cpal` (Rust) |
| Backend | Rust (`axum`, `sqlx`), PostgreSQL, NATS |
| CI/CD | GitHub Actions (Windows, macOS, Linux, Flatpak, AUR) |
| Linting | Biome, Clippy |

## Requirements

- **Node.js** 22+
- **pnpm** 10+
- **Rust** pinned in [rust-toolchain.toml](../rust-toolchain.toml) (installed automatically by `rustup`)

## Local development

### Quick start

```bash
git clone https://github.com/zxcloli666/SoundCloud-Desktop.git
cd SoundCloud-Desktop
(cd ui && pnpm install --frozen-lockfile && pnpm build)
cargo run -p scd-shell-native --bin scd-native-dev
```

### Dev binaries and data directories

- `cargo run -p scd-shell-native --bin scd-native-dev` starts the native `tao` + `wry` shell on a fresh temporary data directory and prints its path.
- `cargo run -p scd-host --bin scd-host-dev` starts the host without a native window, prints `http://127.0.0.1:<port>/#t=<token>`, and serves until Ctrl-C. Open the URL in a browser; native window buttons return a `port` error there.
- `cargo run -p scd-shell-native --bin soundcloud-desktop` runs the production shell against the real `com.soundcloud.desktop` app directories.
- Pass `-- --data-dir <path>` to dev binaries to use a specific data directory instead of a temp dir (audio cache goes to `<path>/cache`).

### HTTP/WS bridge and HMR

- Each `#t=<token>` URL is one-time and expires after 2 minutes; after `/auth` succeeds, the session lives in an `HttpOnly; SameSite=Strict` cookie.
- Both dev binaries serve `ui/dist` by default (`pnpm build` in `ui/`).
- Set `SCD_DEV_UI=http://127.0.0.1:1420` with `pnpm dev` running in `ui/` to proxy UI requests (including Vite HMR) while keeping `/auth`, `/rpc`, `/ws`, and `/m/` on the Rust host. In dev proxy mode the CSP permits inline scripts for the React Refresh preamble.
- Media and file routes live under `GET /m/<prefix>/<path>` (session cookie required, HTTP `Range` supported). Covers use `/m/img/<payload>`.
- `/ws` also multiplexes binary streams. Send `{"type":"listen","streams":[..]}` to receive `{"type":"streams","ids":{name:id}}`; `unlisten` or closing the socket stops them. Each binary frame starts with a 1-byte stream id (`1..255`, per socket) followed by the payload. `player.spectrum` sends 64 little-endian `f32` values (256 bytes) at ~30 Hz and runs the analyser only while a socket listens. Unknown or out-of-scope stream names are omitted from `ids`.
- Gaining main window focus refreshes the audio output device list in the host (`output.list`).

### TypeScript RPC schema and SoundCloud-Core

- Run `pnpm gen` inside `ui/` (or `sh scripts/gen-rpc-types.sh`) to regenerate `ui/src/core/gen/rpc.ts` from the Rust schema. CI fails when `rpc.ts` is stale.
- Workspace dependencies pull shared crates from the `main` branch of [SoundCloud-Core](https://github.com/zxcloli666/SoundCloud-Core). `sc-audio` and `sc-auth` are patched to `vendor/` for Android/audio fixes; their pinned upstream commit, local-file list and update procedure are documented in [vendor/README.md](../vendor/README.md). Run `scripts/vendor-sync.sh --check` to verify that only `vendor/local-files.txt` differs from upstream. For local co-development across both repos, point `SCD_CORE_DIR` at `../Core` or add an untracked `[patch."https://github.com/zxcloli666/SoundCloud-Core"]` block.

## Android

The Android port lives in [shell/android/](../shell/android) and [android/](../android): a Rust `cdylib` starts the full `scd-host` composition with `Setup::android(data_dir, cache_dir, log_dir)` and embedded `ui/dist` over loopback `scd-http`, while Kotlin `SoundCloudApplication`/`HostController` own the host process and `MainActivity` loads a fresh one-time URL in a `WebView`. Activity lifecycle maps to host window/surface visibility; rotation stays in-place, Back first asks the page (`window.__scdBack`) to close mobile overlays and then follows WebView history, `sc://` intents reach `Host::open_urls`, and `Window`/`Opener`/`FilePicker` ports have Android implementations (document picker files, app-specific export save, external URL intents). Edge-to-edge system bars, display cutout and IME insets are applied as root padding on API 30+ (`setDecorFitsSystemWindows(false)` + `OnApplyWindowInsetsListener`). The UI forces the mobile shell on Android (`ui/src/core/platform.ts`), hides desktop-only settings (`DesktopOnly`) and adapts the mobile chrome to touch, landscape and tablets. The Android host is composed from `Capabilities::android()` (`host/src/capabilities.rs`): desktop shell integrations (tray, mini player, hotkeys, wallpaper, Discord, OBS, updater, autostart, call proxy), microphone features (voice assistant and track recognition), local ONNX lyrics alignment/models and desktop mobile sync are skipped, while chats, rooms, native notifications and payments remain enabled; `scd-surface`, `scd-tray`, `scd-dialogs`, `scd-lyrics-align` and the voice network server have Android no-op/unsupported fallbacks. Chat notifications use a custom `scd-notify` driver (`shell/android/src/notify.rs`) and Kotlin `ChatNotifications`, with notification clicks routed back into host click handlers via `HostBridge.notificationClick`; chat attachments use the SAF document picker and chat keys use Android Keystore. Payments use a native `sc_pay::PayWindow` driver (`shell/android/src/pay.rs` + `PayActivity.kt`) that checks navigation against `PayPageJudge` and feeds page-start results back into the host card runner. Audio plays through cpal's AAudio backend (the JNI context comes from `ndk-context`, registered by `HostBridge.setAndroidContext`), while `scd-media-keys` uses an Android backend: `shell/android/src/media.rs` pushes metadata/playback to `MediaPlayback`, which drives `MediaPlaybackService` (foreground service, `MediaSession`, media notification, audio focus, noisy receiver, wake lock) and feeds `MediaSession`/notification commands back into host `MediaKeyEvent`s. `scripts/android-build.sh` builds static Android `libopus` and the host libraries for `arm64-v8a`/`x86_64`. Gradle derives `versionName` from the root `Cargo.toml` `[workspace.package]` version (also exposed to Kotlin as `BuildConfig.VERSION_NAME`), syncs the NDK `libc++_shared.so` runtime before packaging, and removes stale `libsherpa-onnx-c-api.so` and `libonnxruntime.so` files. Android voice, recognition and local lyrics alignment are disabled; `sherpa-onnx` is target-gated out of `voice-speech`/`voice-tts` and `ort`/`sherpa-onnx-sys` are target-gated out of `scd-lyrics-align` on Android, so ONNX Runtime is not linked or packaged. Build instructions, verified results and remaining limitations are in [android/README.md](../android/README.md).

## Production build

```bash
(cd ui && pnpm install --frozen-lockfile && pnpm build)
cargo build --release -p scd-shell-native --locked
```

Output binary: `target/release/soundcloud-desktop` (Windows: `soundcloud-desktop.exe`). UI sourcemaps go to `ui/dist-maps/`.

## Checks

```bash
(cd ui && pnpm build && pnpm check && pnpm test)
scripts/vendor-sync.sh --check
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

UI tests include real React DOM behavior tests (`ui/tests/ui-behavior.test.mjs`, `mobile-behavior.test.mjs`, `downloaded-tracks.test.mjs`) backed by a tiny DOM shim in `ui/tests/mini-dom.mjs`; they exercise effect-driven retry/fallback, mobile i18n updates without remount, sheet drag dismiss/cancel, back-handler stacking, portal menus, live downloads and toast dismissal instead of matching rendered HTML strings.

## Packaging and Linux metadata

- **Packaging CLI** (`installer/package/`, crate `scd-package`): builds `.app`/`.app.tar.gz`/styled DMG on macOS, `.deb`/`.rpm`/AppImage on Linux, `setup.exe`/WiX MSI on Windows, fetches Microsoft Evergreen `MicrosoftEdgeWebview2Setup.exe`, renders AppStream metainfo (native and Flatpak IDs), signs updater artifacts with `minisign`, and generates verified tag-pinned `latest.json`.
- **Windows installer** (`installer/windows/`, crate `scd-installer-windows`): build `soundcloud-desktop.exe` (`-p scd-shell-native --bin soundcloud-desktop`) and `soundcloud-uninstall.exe` (`-p scd-installer-windows --bin soundcloud-uninstall`), place them into a staging directory as `soundcloud-desktop.exe` and `uninstall.exe`, and build `soundcloud-setup.exe` with `SCD_SETUP_PAYLOAD_DIR=<staging_dir>` (optional `SCD_SETUP_VERSION=<ver>`): `cargo build --release --locked -p scd-installer-windows --bin soundcloud-setup`. `build.rs` embeds the staging directory as a zstd tar archive.
- **Linux AppStream metadata** (`installer/linux/com.soundcloud.desktop.metainfo.xml`): references the 4 PNG screenshots in `installer/linux/screenshots/` (`screenshot-home.png`, `screenshot-search.png`, `screenshot-library.png`, `screenshot-settings.png`) at `https://github.com/zxcloli666/SoundCloud-Desktop/releases/download/<version>/screenshot-<name>.png`. Release builds upload those 4 PNGs alongside release assets.

## Soak runs

`node scripts/soak/run.mjs <mode> [options]` runs a real build against a stub API with a temporary data directory and samples CPU, memory, and WebView processes. Results go to `target/soak` unless `--out-dir` is set.

- Modes:
  - `active`: preview binary in headless Brave (`--preview-bin`)
  - `tray` and `idle`: native shell (`--shell-bin`) hidden to tray or left idle
  - `miniplayer`: native shell with the main window hidden and mini-player open (renders/sec, damage area, renders while paused; `--mini-mode game|normal`, `--mini-look compact|full`, `--pause <sec>`)
  - `analyze`: charts from a CSV
  - `diff-heaps`: heap diffing
- Example:

```bash
node scripts/soak/run.mjs miniplayer --shell-bin target/debug/scd-native-dev --duration 600 --pause 60
```
