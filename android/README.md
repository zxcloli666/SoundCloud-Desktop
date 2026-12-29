# Android shell (stage 2)

The Android app runs the full `scd-host` composition in-process behind a
process-wide application shell:

- Rust `cdylib` built with `cargo-ndk` for `arm64-v8a` and `x86_64`
  (`scd-shell-android`, `full-host` feature enabled by default);
- `SoundCloudApplication` owns `HostController`; the host starts once per
  process, survives Activity destruction/recreation, and stops when the
  Activity finishes;
- the Activity maps `onResume` / `onPause` / `onStop` to host window and surface
  visibility, so host projections pause while the app is in the background;
- each Activity/WebView gets a fresh one-time host URL from `Host::issue_main_url`
  (current route is restored from the host store); cookies/localStorage persist
  in the WebView data directory and are flushed on pause/stop;
- rotation and multi-window changes are handled without recreating the Activity
  (`configChanges`), while a destroyed/recreated Activity asks the live host for
  a fresh URL instead of replaying a consumed token;
- `sc://...` deep links are routed through `Host::open_urls` (including auth
  and chat links); external links leave the WebView through Android `Intent`;
- Back/predictive Back goes through WebView history, then finishes the Activity;
- errors show a retry screen; a crashed WebView renderer is recovered.

Android ports implemented in `shell/android/src/{ports,jni_bridge,picker}.rs`:

- `Window`: minimize moves the task to back, close finishes the Activity,
  fullscreen toggles immersive system bars, and fullscreen state is reflected in
  the host `WindowState`; maximize/drag are no-ops on mobile;
- `Opener`: external URLs open with `Intent.ACTION_VIEW`; revealing files/folders
  is reported as unsupported until storage/SAF work;
- `FilePicker`: Open File(s) uses Android's document picker and copies selected
  content into the app cache (because the host port consumes filesystem paths);
  Save exports into the app-specific external Downloads directory; folder
  selection stays unavailable until stage 5 SAF storage support.

`--no-default-features` still builds the stage-0 minimal self-contained server
with a single logged-out `auth.session` slice, which is useful as a fallback
when debugging the WebView shell alone.

## Lifecycle

- `SoundCloudApplication.onCreate` creates `HostController` and starts the host
  on a worker thread.
- `MainActivity` requests a fresh URL, creates one WebView, and binds lifecycle
  callbacks. Rotation is handled in-place via `configChanges`.
- When the Activity is finishing (Back/last task exit), `onDestroy` stops the
  host; a backgrounded Activity only marks the host surface hidden.
- Deep links arriving before the host is ready are queued in `HostController`
  and dispatched after startup.

## Verified in stage 1

- `cargo ndk -P 26 -t arm64-v8a -t x86_64 build --release -p scd-shell-android --features full-host`
  links both native libraries with the static Android `libopus`;
- `./gradlew assembleDebug` builds the APK and syncs runtime libraries
  (`libc++_shared.so`, `libonnxruntime.so`, `libsherpa-onnx-c-api.so`);
- on the API 35 x86_64 emulator the app starts the full host
  (`host ready: http://127.0.0.1:<port>`), loads the real login page with
  `/rpc/login.providers_refresh 200`, reports zero JS errors, and creates host
  state (`files/scd/state`, `files/scd/chat`, `call_device.json`);
- desktop formatting and clippy for the touched crates and `scd-host` stay
  green.

## Verified in stage 2

- Android Rust full-host and minimal (`--no-default-features`) clippy pass;
- Kotlin compiles (`./gradlew compileDebugKotlin` / `assembleDebug`);
- emulator API 35 x86_64, `full-host` APK:
  - cold start starts the host from `SoundCloudApplication`, issues a fresh URL
    and renders the signed-in home page with `"errors":[]`;
  - portrait ↔ landscape rotation is handled in place: same process/Activity,
    no `onDestroy`, no WebView reload, no new host URL;
  - HOME → reopen maps to `onPause` → `onStop` → `onResume` and host
    active/visible transitions, keeping the WebView and host alive;
  - `am start -a android.intent.action.VIEW -d "sc://auth?code=test&state=test"`
    reaches `onNewIntent` → `Host::open_urls` (`dispatching app link` /
    `opening app link`), no crash;
  - Back finishes the Activity (`finishing=true`), `onDestroy` calls
    `HostBridge.stop()` and the loopback server socket closes (no LISTEN);
  - `am force-stop` → cold start starts a new host process and restores the
    persisted login/cookies;
  - a WebView renderer crash under emulator memory pressure triggers
    `onRenderProcessGone`, shows the error screen, and Retry requests a fresh
    one-time URL from the live host.

## Platform split

- `Setup::android(data_dir, cache_dir, log_dir)` disables desktop integrations
  (tray, hotkeys, media keys, notifications, Discord, OBS, updater, wallpaper,
  voice, autostart, single-instance lock, mobile sync keys) and runs the host in
  silent audio mode.
- `scd-surface` has an Android no-op `PlatformSurface`; `scd-tray` and
  `scd-dialogs` move their desktop-only dependencies (`tray-icon`, `muda`, `rfd`)
  to desktop target dependencies and return unavailable/disabled behaviour on
  Android.
- `scd-voice-agent` compiles voice network listen/Opus clip paths as Android
  stubs (voice is disabled in `Setup::android` until stage 7).
- `sc-audio`/`sc-audio` decoding still needs `audiopus` → `audiopus_sys`, whose
  build script uses autotools and does not cross-compile. `scripts/android-build.sh`
  builds a static Android `libopus.a` per ABI and passes `LIBOPUS_STATIC=1` /
  `LIBOPUS_LIB_DIR` so `audiopus_sys` links it instead of building for the host.
- `android/app/build.gradle.kts` has a `syncNativeRuntimeLibs` task that copies
  the NDK C++ runtime and prebuilt voice libraries into `jniLibs` before the APK
  is packaged.

## Remaining limitations

- Audio playback is not wired yet: `Engine` runs in silent mode because cpal
  AAudio needs `ndk-context`, a foreground service and Android audio focus
  (stage 4). The host currently lives in `Application` (no foreground service).
- SAF folder selection, SAF create-document dialogs, persisted tree permissions,
  Android Keystore, offline downloads and public storage permissions are still
  pending (stage 5). Current Save writes into the app-specific external
  Downloads folder, and Open File(s) copies selected documents into app cache.
- Reveal/open-folder opener actions are unsupported on Android until storage
  integration (stage 5).
- The desktop settings/integrations are still registered and visible; mobile UI
  auto-enable, hiding desktop modules and app packaging (stages 3, 6, 8) are
  pending.
- Debug APK is large (both ABIs, unstripped native libraries); release ABI
  splits, stripping and minification are stage 8 work.
- Voice assistant listening/network clips are stubbed out on Android (stage 7).

## Prerequisites

- JDK 17 and `JAVA_HOME`;
- Android SDK platform 35 and build-tools 35;
- Android NDK `27.2.12479018` (`ANDROID_NDK_HOME`);
- `cargo-ndk` and Rust targets `aarch64-linux-android`, `x86_64-linux-android`;
- autotools (`autoconf`, `automake`, `libtool`) plus `make` and a C compiler for
  the static `libopus` build;
- `pnpm build` in `ui/` so `ui/dist` exists before compiling the Rust library.

## Build

```bash
export ANDROID_HOME="$HOME/Android/Sdk"
export ANDROID_NDK_HOME="$ANDROID_HOME/ndk/27.2.12479018"
export JAVA_HOME="$HOME/.local/android-tools/jdk17"
export PATH="$HOME/.cargo/bin:$JAVA_HOME/bin:$PATH"

(cd ui && pnpm build)

# Builds static libopus and both Android ABIs; defaults to 2 cargo jobs.
./scripts/android-build.sh
# On a RAM-constrained machine override the job count:
# CARGO_BUILD_JOBS=1 ./scripts/android-build.sh

cd android
./gradlew assembleDebug --max-workers=2
```

`scripts/android-build.sh` accepts `arm64-v8a`, `x86_64` or `all` and invokes
`cargo ndk -P 26` (API 26 matches `minSdk = 26` and makes `libaaudio.so` visible
to the linker). Building by hand requires the static opus environment variables:

```bash
LIBOPUS_STATIC=1 LIBOPUS_NO_PKG=1 \
LIBOPUS_LIB_DIR="$PWD/target/android-opus/arm64-v8a/lib" \
cargo ndk -P 26 -t arm64-v8a -o android/app/src/main/jniLibs \
  build --release -p scd-shell-android --features full-host
```

The APK is at `android/app/build/outputs/apk/debug/app-debug.apk`.

## Smoke run

```bash
adb install -r android/app/build/outputs/apk/debug/app-debug.apk
adb shell am start -n com.soundcloud.desktop.android/.MainActivity
adb logcat -s SCD-Android
```

Expected log lines: `host ready`, `host url issued: http://127.0.0.1:<port>`,
`loading host url: http://127.0.0.1:<port>`, `page finished: ...`, and (in debug
builds) a `dom:` line containing the real login page with `"errors":[]`.

Useful checks:

```bash
# deep link while the app is running
adb shell am start -a android.intent.action.VIEW -d "sc://auth?code=test&state=test"

# background and return
adb shell input keyevent KEYCODE_HOME
adb shell am start -n com.soundcloud.desktop.android/.MainActivity

# rotation in-place
adb shell settings put system accelerometer_rotation 0
adb shell settings put system user_rotation 1
adb shell settings put system user_rotation 0
```

On Linux desktop hosts use `-no-snapshot` when starting the AVD
(`emulator -avd scd-poc -no-window -no-audio -no-snapshot ...`); the emulator
wrapper can segfault after startup while the QEMU child remains reachable
through `adb`.
