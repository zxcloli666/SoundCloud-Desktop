# Android shell (stage 1)

The Android app now runs the full `scd-host` composition in-process:

- Rust `cdylib` built with `cargo-ndk` for `arm64-v8a` and `x86_64`
  (`scd-shell-android`, `full-host` feature enabled by default);
- JNI bridge starts `Host::start` with `Setup::android(data, cache, logs)`,
  returns the loopback token URL, and stops the host when the activity exits;
- `scd-http` serves the embedded `ui/dist` and all host RPC/slices;
- Android `WebView` loads the token URL and persists cookies/localStorage;
- cleartext traffic is allowed only for `127.0.0.1` and `localhost`.

`--no-default-features` still builds the stage-0 minimal self-contained server
with a single logged-out `auth.session` slice, which is useful as a fallback
when debugging the WebView shell alone.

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
  (stage 4).
- File pickers/SAF, Android Keystore, offline downloads and storage permissions
  are still desktop/in-memory (stage 5).
- The desktop settings/integrations are still registered and visible; mobile UI
  auto-enable, lifecycle, save/restore and app packaging (stages 2, 3, 6, 8) are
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
adb logcat -s SCD-PoC
```

Expected log lines: `host ready: http://127.0.0.1:<port>`,
`page finished: http://127.0.0.1:<port>`, and a `dom:` line containing the real
login page with `"errors":[]`. On Linux desktop hosts use `-no-snapshot` when
starting the AVD (`emulator -avd scd-poc -no-window -no-audio -no-snapshot ...`);
the emulator wrapper can segfault after startup while the QEMU child remains
reachable through `adb`.
