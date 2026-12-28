# Android PoC (stage 0)

Minimal Android shell proving the porting approach:

- Rust `cdylib` built with `cargo-ndk` for `arm64-v8a` and `x86_64`;
- JNI bridge starts a loopback `scd-http` server with the embedded `ui/dist`;
- Android `WebView` authenticates with the one-time token URL;
- cleartext traffic is allowed only for `127.0.0.1` and `localhost`.

The current default build starts a minimal `sc-app` server with a single
declared `auth.session` slice (logged out) so the embedded UI renders the login
page. The full `scd-host` composition is behind the optional `full-host` Cargo
feature until the desktop modules are split in stage 1.

## Verified in stage 0

- `cargo ndk -t arm64-v8a check -p scd-shell-android` and clippy pass;
- the Rust library links for `arm64-v8a` and `x86_64`;
- `./gradlew assembleDebug` produces an installable APK;
- on the API 35 x86_64 emulator the app starts the loopback host
  (`host ready: http://127.0.0.1:<port>`) and renders the real React login page
  in the WebView;
- checked crates that already pass Android `cargo ndk check`: `scd-app-icon`,
  `scd-autostart`, `scd-badge`, `scd-boot`, `scd-call`, `scd-chat`.

## Known blocker

`scd-host` cannot be compiled for Android as-is. First failure:

- `utils/scd-surface/src/surface.rs:12` imports `crate::platform::PlatformSurface`,
  which is only implemented for Linux, macOS and Windows. It is pulled by
  `scd-tray`, `scd-miniplayer` and `scd-native-ui`, direct dependencies of
  `scd-host`.

`host/Cargo.toml` also lists desktop-only crates unconditionally; stage 1 moves
them behind platform capabilities/features. `sc-audio` uses `cpal 0.17`, which
has an Android AAudio backend, but it still has to be validated with a JNI
`ndk-context` and foreground playback service.

## Prerequisites

- JDK 17;
- Android SDK platform 35 and build-tools 35;
- Android NDK `27.2.12479018`;
- `cargo-ndk` and Rust targets `aarch64-linux-android`, `x86_64-linux-android`;
- `pnpm build` in `ui/` so `ui/dist` exists before compiling the Rust library.

## Build

```bash
export ANDROID_HOME="$HOME/Android/Sdk"
export ANDROID_NDK_HOME="$ANDROID_HOME/ndk/27.2.12479018"
export PATH="$HOME/.cargo/bin:$PATH"

(cd ui && pnpm build)

cargo ndk \
  -t arm64-v8a -t x86_64 \
  -o android/app/src/main/jniLibs \
  build --release -p scd-shell-android

cd android
./gradlew assembleDebug
```

The APK is at `android/app/build/outputs/apk/debug/app-debug.apk`.

## Smoke run

```bash
adb install -r android/app/build/outputs/apk/debug/app-debug.apk
adb shell am start -n com.soundcloud.desktop.android/.MainActivity
adb logcat -s SCD-PoC
```

Expected log lines: `host ready: http://127.0.0.1:<port>` and
`page finished: http://127.0.0.1:<port>`.
