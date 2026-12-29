# Desktop crates

Desktop-only Rust crates and workspace modules in this repository. Shared cross-platform crates live in [SoundCloud-Core](https://github.com/zxcloli666/SoundCloud-Core). See [technical.md](technical.md) for architecture, build commands, and local development.

## Top-level modules

- [`host/`](../host) (`scd-host`): composes `sc-app` with all Core and `scd-*` modules, runs desktop UI view-model slices, manages lifecycle and drag-and-drop fanout, starts `scd-http`, and ships the `scd-host-dev` browser binary.
- [`shell/native/`](../shell/native) (`scd-shell-native`): native `tao` + `wry` shell (`soundcloud-desktop` and `scd-native-dev`) that opens the main window (dropping the main webview when hidden to tray), native mini-player, custom tray menu, and payment webview against `scd-http`, implements `sc_app::Window` and `sc_pay::PayWindow`, and forwards OS window/drop/open events to `host/`.
- [`shell/android/`](../shell/android) (`scd-shell-android`): Android JNI bridge that starts the full `scd-host` composition with `Setup::android` (and exposes a `--no-default-features` minimal stage-0 fallback), manages host lifecycle commands, and implements Android `Window`/`Opener`/`FilePicker` ports plus JNI picker callbacks.
- [`android/`](../android): Android Gradle shell (`SoundCloudApplication` + `HostController` + `MainActivity`/WebView lifecycle), deep links/back handling, runtime native-library sync and build notes; [`scripts/android-build.sh`](../scripts/android-build.sh) builds static `libopus` and the Android host for `arm64-v8a`/`x86_64`.
- [`installer/package/`](../installer/package) (`scd-package`): release packaging CLI assembling macOS `.app`/`.app.tar.gz` and styled DMG (`scd-paint` 1x/2x), Linux `.deb`/`.rpm`/AppImage/metainfo, Windows `setup.exe` and WiX MSI, minisign signatures, WebView2 bootstrapper fetch, and `latest.json`.
- [`installer/windows/`](../installer/windows) (`scd-installer-windows`): native Windows installer (`soundcloud-setup`) and uninstaller (`soundcloud-uninstall`) on `scd-paint`/`scd-surface`/`scd-native-ui`, embedding a zstd-compressed payload from `SCD_SETUP_PAYLOAD_DIR`, keeping installer flag and registry compatibility, and bootstrapping WebView2 with Microsoft Authenticode verification.
- [`installer/linux/`](../installer/linux): AppStream metadata (`com.soundcloud.desktop.metainfo.xml`) and 1280x800 PNG store screenshots (`screenshots/`).
- [`ui/`](../ui): React 19 + Vite + TypeScript renderer subscribing to slices over `/ws` and calling `/rpc/<method>`.

## Utility crates

| Crate | What it is |
|---|---|
| [`scd-app-icon`](../utils/scd-app-icon/README.md) | Desktop `AppIconDriver` for macOS Dock, Windows window/taskbar/shortcuts, and Linux hicolor icons |
| [`scd-autostart`](../utils/scd-autostart/README.md) | OS login autostart (LaunchAgent, HKCU Run, XDG `.desktop`, Flatpak portal) and `startMinimized` state |
| [`scd-badge`](../utils/scd-badge/README.md) | Desktop `sc_notify::Badge` for macOS Dock tile, Windows `ITaskbarList3` overlay, and Linux Unity D-Bus |
| [`scd-boot`](../utils/scd-boot/README.md) | Early env snapshot, software render mode, Linux GPU/NOFILE/FD monitor, WebView wipe, relaunch, and zoom math |
| [`scd-call`](../utils/scd-call/README.md) | Call-proxy agent supervisor over `call-client` with HRW node probes, opt-in flag, and STAR gate |
| [`scd-chat`](../utils/scd-chat/README.md) | Desktop chat folder resolution, roaming-to-local relocation, and `chat.dock` layout store |
| [`scd-diag`](../utils/scd-diag/README.md) | OS version detection, `InstallKind` labels, `AppMeta` builder, and log/report reveal RPCs |
| [`scd-dialogs`](../utils/scd-dialogs/README.md) | Desktop `sc_app::FilePicker` over `rfd` with single-dialog concurrency guard and window parenting |
| [`scd-discord`](../utils/scd-discord/README.md) | Discord Rich Presence worker synced with player, settings, lyrics, and Listen Together rooms |
| [`scd-first-run`](../utils/scd-first-run/README.md) | Native first-run dialogs for macOS Move to Applications (DMG eject, translocation) and Linux AppImage menu integration, plus `first-run.json` prefs |
| [`scd-hotkeys`](../utils/scd-hotkeys/README.md) | Global keyboard shortcut validation and native X11/Windows/macOS registration plus voice push-to-talk |
| [`scd-http`](../utils/scd-http/README.md) | Local loopback HTTP/WS server (`/auth`, `/rpc`, `/ws`, `/m/`, embedded or proxied UI) with Host/Origin/CSP guards |
| [`scd-instance`](../utils/scd-instance/README.md) | Single-instance lock, authenticated loopback arg handoff, `sc://` URL scheme registration, and safe-mode flag |
| [`scd-keychain`](../utils/scd-keychain/README.md) | OS keychain plus `0600` file-vault fallback implementing `sc_chat::KeyStore` and `sc_chat_runtime::Vault` |
| [`scd-media-keys`](../utils/scd-media-keys/README.md) | OS Now Playing and media keys over `souvlaki` (macOS, Windows SMTC, Linux MPRIS) with `HeadsetHook` |
| [`scd-miniplayer`](../utils/scd-miniplayer/README.md) | Native mini-player scene, named layout slots, normal/game modes, click-through indicator, and per-monitor placement |
| [`scd-mobile-sync`](../utils/scd-mobile-sync/README.md) | Sandboxed Lua 5.4 client-side mobile sync runner with Ed25519 signed bundle verification, SSRF guard, and native WebView host |
| [`scd-native-ui`](../utils/scd-native-ui/README.md) | Reusable `scd-paint` widget and dialog kit: theme tokens, font/cover loaders, Lucide icons, focus traversal, widgets, and shared dialog primitives |
| [`scd-netprobe`](../utils/scd-netprobe/README.md) | Desktop `sc_net::SystemProxy` and `sc_netcheck::NetProbe` (OS proxy, TCP info, VPN, DPI/process probes) |
| [`scd-notify`](../utils/scd-notify/README.md) | Desktop `sc_notify::Notifier` for macOS `UNUserNotificationCenter`, Windows WinRT toasts, and Linux D-Bus |
| [`scd-obs`](../utils/scd-obs/README.md) | Local HTTP/SSE OBS overlay server and atomic now-playing `.txt` file writer |
| [`scd-opener`](../utils/scd-opener/README.md) | Desktop `sc_app::Opener`, root-confined reveal/open RPCs, OS settings links, and webview navigation policy |
| [`scd-paint`](../utils/scd-paint/README.md) | Platform-neutral CPU 2D scene renderer (`tiny-skia`, `resvg`, `cosmic-text`) with damage tracking, blur, animations, hit testing, and AccessKit nodes |
| [`scd-settings`](../utils/scd-settings/README.md) | Desktop-only preferences in `sc-store`, Wallhaven API key in keychain, and perf probe evaluation |
| [`scd-storage`](../utils/scd-storage/README.md) | Audio cache root resolution, two-pass relocation with progress/rollback, and stale-root sweep |
| [`scd-surface`](../utils/scd-surface/README.md) | Transparent `tao` OS window and per-pixel alpha presentation layer for `scd-paint` with native backdrop materials, click-through, and AccessKit |
| [`scd-themes`](../utils/scd-themes/README.md) | Community theme catalog, CSS/SVG sanitization, 20 s trial, crash sentinel, custom assets/fonts, and look vars |
| [`scd-transcode`](../utils/scd-transcode/README.md) | Desktop `sc_cache::Transcoder` over `ffmpeg` (auto-acquire, `.m4a` remux/encode, duration probe, tagged export) |
| [`scd-tray`](../utils/scd-tray/README.md) | System tray icon/menu, close-to-tray policy, shared tray anchor placement, custom menu panel, and taskbar buttons |
| [`scd-updater`](../utils/scd-updater/README.md) | Signed manifest update checker, minisign verification, stall-checked download, and per-install-kind installer |
| [`scd-wallpaper`](../utils/scd-wallpaper/README.md) | Local/online wallpaper manager, OS desktop-wallpaper following, slideshow rotation, and `/m/wallpapers` route |
| [`scd-voice-agent`](../utils/voice/scd-voice-agent/README.md) | Host voice assistant: persistence, `voice-engine` lifecycle, models, hotkeys, headset hook, executor, and LLM chat |
| [`utils/voice`](../utils/voice/README.md) | Standalone workspace of 10 `voice-*` local ASR/TTS/NLU/audio/chat engine crates used by `scd-voice-agent` |

`utils/call/client` and `utils/decrypt-client` are compile-time mocks replaced by private crates in CI release builds.
