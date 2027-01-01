# Android shell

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
- Back/predictive Back first asks the page (`window.__scdBack()` closes the
  fullscreen player, queue drawer and other overlays), then follows WebView
  history, then finishes the Activity;
- edge-to-edge system bars are handled in `MainActivity`: `setDecorFitsSystemWindows(false)`
  on API 30+, a root `OnApplyWindowInsetsListener` applies status/navigation
  bar, display cutout and IME insets as padding, and the bars are transparent
  over the app background (`#08080A`); API 26–29 keep the fitted decor with a
  matching bar color and `adjustResize` for the keyboard;
- errors show a retry screen; a crashed WebView renderer is recovered;
- playback continues in a foreground service: `MediaPlaybackService` owns the
  `MediaSession` and the media notification (controls, cover art, audio focus,
  wake lock), so audio keeps playing while the app is backgrounded or the screen
  is off.

## Mobile UI (stage 3)

- `ui/src/core/platform.ts` detects Android from the WebView user agent;
  `ui/src/core/mobile.ts` forces the mobile shell mode on Android regardless of
  the stored `scd.mobile_ui` preference, so the mobile UI is the only shell
  there;
- desktop-only settings and overlays are hidden on Android through
  `ui/src/settings/DesktopOnly.tsx`: startup/autostart, close-to-tray, hotkeys,
  app icon, UI scale, desktop layout, mini player, the mobile-UI toggle,
  Discord/OBS integrations, update checker, log-folder button, storage
  relocation card and the voice category (the Android host does not implement
  them);
- `ui/index.html` keeps the standard viewport; safe-area padding comes from the
  native insets listener, while mobile chrome (`MobileHeader`, `MobileTabBar`,
  `MobilePlayerBar`, `MobileNowPlaying`) adds `env(safe-area-inset-*)` for
  embedding environments that expose it;
- touch polish: `touch-action: manipulation` for buttons/links, `pan-y` for the
  seek bar, `overscroll-behavior: none/contain`, hidden scrollbars, larger touch
  targets in the header/player, `:active` feedback, `user-select: none` on the
  player chrome, and `@media (hover: none)` hover resets;
- responsive layout: landscape phones get a shorter header/player and tighter
  page padding; wide screens and tablets center the mobile column (`max-width: 760px`)
  and cap the dock/player width at 560px;
- the expanded Now Playing view stays in the normal window (no immersive
  fullscreen), closes on the system Back gesture or a downward swipe, changes
  tracks with left/right swipes and keeps the queue in its top bar so Back from
  the queue returns to the player;
- mobile screens scroll underneath the floating player and dock so page
  backgrounds reach the bottom of the screen; page roots get end padding so the
  last rows still scroll fully above the player;
- mobile rework: Library header shows the avatar, the account name in its Star
  nickname style, a Star customization button on the right of the account, sync
  progress, "Play your sound" and a settings button on its right (the top header
  keeps only the brand and search); settings' sticky search rail sits flush under
  the mobile header; track rows drop the index and desktop columns like History;
  the Home shelf tabs scroll horizontally; the Offline tab uses the History row
  style and the comments-style empty state; Moments keeps only the progress rail,
  drops the heading and the next-moment preview, moves the filters under the
  stage, centers the card and navigates by swiping down/up; playlists hide the
  Back button and the "Find in playlist" field and use compact action buttons
  under the title; Now Playing keeps download then like next to the title; the
  mini player supports swipe up to expand and left/right to change tracks;
  Lyrics/Comments open full-width without the left player column and without the
  panel collapse button;
- theme trials (`themes.try_start`) have no countdown timeout: the Keep/Revert
  bar stays until the user picks Keep or Revert (the old 20 s auto-revert is
  gone);
- row menus on mobile open from a trailing "..." button (long press is disabled
  for those rows) and slide up from the bottom edge as a sheet with a scrim,
  closable by tapping outside or with the system Back gesture.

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
- `./gradlew assembleDebug` builds the APK and syncs the NDK runtime library
  (`libc++_shared.so`); stale `libsherpa-onnx-c-api.so` and `libonnxruntime.so`
  copies are removed because no local model features are linked on Android;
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

## Verified in stage 3

- UI: `pnpm check`, `pnpm build` and the UI test suite pass, including new
  `tests/mobile-platform.test.mjs` coverage for Android user-agent detection,
  forcing the mobile shell on Android, hiding desktop-only settings and the
  Back bridge;
- Android: Kotlin compiles (`./gradlew assembleDebug`), x86_64 host rebuilt with
  the updated `ui/dist`;
- emulator API 35 x86_64, `full-host` APK:
  - cold start renders the mobile shell directly (`MobileHeader` search/settings,
    floating `MobilePlayerBar`, rounded bottom dock) with zero JS errors and no
    desktop titlebar/sidebar;
  - `insets padding: 0,128,0,63` in portrait and `128,63,0,63` in landscape keep
    the UI clear of the status/navigation bars and the display cutout;
  - rotating to landscape switches the header/player to compact metrics and
    centers the mobile column and dock on the wide screen;
  - focusing a text field raises the IME and pads the bottom by the keyboard
    height (`insets padding: 0,128,0,883`); Back hides the keyboard first and
    restores the padding;
  - tapping the player bar opens the fullscreen Now Playing, sends
    `window action: fullscreen fullscreen=true` (immersive bars hidden, cutout
    still padded); system Back closes the overlay, sends
    `window action: fullscreen fullscreen=false`, restores `0,128,0,63` and keeps
    the Activity running;
  - Settings on Android hides the voice category and the desktop-only cards
    (startup/autostart, close-to-tray, hotkeys, app icon, UI scale, layout,
    mobile-UI toggle, mini player, Discord/OBS, updater, log-folder button), and
    the settings search no longer shows the `Ctrl F` hint.

## Platform split

- `Setup::android(data_dir, cache_dir, log_dir)` uses `Capabilities::android()`
  (`host/src/capabilities.rs`) to build a trimmed host: desktop tray, mini
  player, global hotkeys, wallpaper, Discord, OBS, updater, autostart, desktop
  layout mutations, call proxy, voice/microphone features (voice assistant and
  track recognition), local ONNX lyrics alignment/models, desktop file-manager
  reveal and mobile companion sync are not registered. Chats, rooms, native notifications and payments stay enabled. Audio is not silent: the host opens cpal's AAudio output, which
  needs the JNI context that `HostBridge.setAndroidContext` registers through
  `ndk-context`.
- Media keys are a custom `scd-media-keys` backend on Android:
  `shell/android/src/media.rs` (`AndroidMediaDriver`) pushes metadata/playback
  to Kotlin and turns `MediaSession`/notification commands back into
  `MediaKeyEvent`s.
- `scd-surface` has an Android no-op `PlatformSurface`; `scd-tray` and
  `scd-dialogs` move their desktop-only dependencies (`tray-icon`, `muda`, `rfd`)
  to desktop target dependencies and return unavailable/disabled behaviour on
  Android.
- `scd-voice-agent` compiles voice network listen/Opus clip paths as Android
  stubs; the voice assistant and track recognition are disabled through
  `Capabilities::android()` and have no UI entry points on mobile.
- `scd-lyrics-align` compiles as a no-op types/handle stub on Android: `ort`
  and `sherpa-onnx-sys` are target-gated out for `target_os = "android"`, and
  the local lyrics sync buttons, dialog cards and settings rows are hidden by
  the `lyrics_align` capability.
- Chat notifications use a custom `scd-notify` driver
  (`shell/android/src/notify.rs`) that calls Kotlin
  `ChatNotifications`/`HostBridge.onChatNotification`. Messages and device
  alerts are posted to Android notification channels with a `PendingIntent`
  carrying the alert id; tapping a notification returns to the Activity and
  dispatches `HostCommand::NotificationClick` back into host notify click
  handlers. `POST_NOTIFICATIONS` is requested on first launch and chat toasts
  work in the foreground.
- Payments use a native Android `PayWindow` implementation
  (`shell/android/src/pay.rs` + `PayActivity.kt`): the host `sc-pay` runner
  opens card/Boosty/3DS pages in an isolated `PayActivity` WebView, enforces the
  same `PayPageJudge` URL allowlist through JNI (`HostBridge.payAllows`), reports
  page starts (`HostBridge.payPageLoaded`) back into the host sandbox judge, and
  closes/finishes with `payClosed`/`payFailed` on Back or renderer failure.
  `Setup::android` embeds `BOOSTY_BUNDLE_KEYS` when provided at build time, just
  like desktop releases; without keys the backend falls back to plain open/qr
  payment flows. Because `pay.scnative.dev` is relay-only in `sc-net`'s edge
  routing (and Android does not run edge health discovery), `host/src/pay.rs`
  starts a loopback HTTP bridge on Android that forwards the `sc-pay` API calls
  directly through `Net::fetch_hop`; this avoids relay timeouts and makes the
  plans/subscription/checkout API reachable. The Star page, Star moments, tag
  shop and recap Pay sync are enabled again on Android.
- `sc-audio` decoding needs `audiopus` → `audiopus_sys`, whose build script uses
  autotools and does not cross-compile. `scripts/android-build.sh` builds a
  static Android `libopus.a` per ABI and passes `LIBOPUS_STATIC=1` /
  `LIBOPUS_LIB_DIR` so `audiopus_sys` links it instead of building for the host.
- `android/app/build.gradle.kts` has a `syncNativeRuntimeLibs` task that copies
  only the NDK C++ runtime (`libc++_shared.so`) into `jniLibs` before the APK is
  packaged, and deletes any stale `libsherpa-onnx-c-api.so` or
  `libonnxruntime.so` left by older builds. Voice ASR/TTS, track recognition and
  local lyrics alignment are disabled on Android; `sherpa-onnx` is target-gated
  out in `voice-speech`/`voice-tts` and `ort`/`sherpa-onnx-sys` are target-gated
  out in `scd-lyrics-align` for `target_os = "android"`, so the host library has
  no ONNX Runtime `NEEDED` entry and no ONNX prerequisite.

## Verified in stage 4

- Sound: `Engine` runs with real output; `dumpsys media.audio_flinger` shows an
  active AAudio track (`44100` Hz stereo, 0 underruns) for the app process;
- MediaSession: `MediaPlaybackService` (foreground service,
  `foregroundServiceType="mediaPlayback"`) publishes an active session and a
  `MediaStyle` notification with cover art, title/artist, seek bar and
  previous/pause/next actions; `dumpsys media_session` reports the app as the
  media button session;
- controls: `cmd media_session dispatch play|pause|next|stop`, the notification
  buttons, media button key events (`KEYCODE_MEDIA_PLAY_PAUSE`) and tapping play
  in the UI all drive the host player and update the notification/session state
  (metadata, `STATE_PLAYING`/`STATE_PAUSED`, position);
- background: playback keeps running after Home and after the screen turns off
  (position keeps advancing, audio track stays active);
- audio focus: focus is requested when playback starts, released on manual
  pause, and the wake lock is held only while playing;
- stop: `cmd media_session dispatch stop` pauses, destroys the service, removes
  the notification and releases the session; the next UI play re-creates the
  service (metadata arrives again from the host).

## Stage 5–7 notes

- Chat hosts (toasts, new-chat/report/delete dialogs, share picker, lightbox,
  backdrop dialogs, upload tray, device alerts and undo toast) are mounted
  globally on mobile; chat links, toast taps and notification clicks navigate
  to `/chats/...` instead of the desktop dock, and desktop dock actions are
  hidden.
- Chat attachments use the existing Android document picker (images are copied
  into app storage and uploaded through the chat media pipeline), while the
  Android Keystore backs chat keys.
- Android Back closes the topmost handler from the UI back-handler stack
  (mobile sheets, modal dialogs, the chat lightbox, Now Playing, queue and
  lyrics overlays) through `window.__scdBack`; notification permission is
  requested after media permission on first launch.
- Mobile sheets and context menus use the shared `MobileSheet` portal: dragging
  down dismisses them, `pointercancel` snaps the card back without closing, and
  Back closes the topmost sheet first. Offline download progress is rendered
  live from `download:` slices and forwarded to `DownloadNotifications`, which
  drives the foreground `DownloadService` notification and the completion
  notification through the shared `NotificationPermission` coordinator.
- On a debug x86_64 build the app starts with `errors: []`, the mobile shell
  renders, and the host exposes the trimmed Android capability set with
  payments enabled through `PayActivity`.

## Remaining limitations

- Payment card-form/3DS bundle flows need `BOOSTY_BUNDLE_KEYS` at build time;
  local builds without the secret expose only the plain URL/QR payment methods.
- Voice assistant, track recognition, local lyrics alignment models and all
  microphone-dependent features are disabled on Android.
- Reveal/open-folder opener actions are unsupported on Android; file-manager
  reveal buttons are hidden (`file_reveal: false`). Selected files are copied
  into app storage, and exports go to the app-specific Downloads directory.
- Desktop host modules (tray, hotkeys, mini player, updater, Discord/OBS,
  wallpaper, autostart, call proxy) are not registered on Android.
- Release builds are split per ABI; release minification is still disabled.

## Version and native dependencies

- The single version source is `[workspace.package].version` in the root
  `Cargo.toml`. `android/app/build.gradle.kts` reads it and sets the APK
  `versionName`; `HostController` passes `BuildConfig.VERSION_NAME` to
  `HostBridge.start` with no hardcoded fallback.
- `syncNativeRuntimeLibs` copies only the NDK `libc++_shared.so` runtime into
  `jniLibs` and removes stale `libsherpa-onnx-c-api.so` / `libonnxruntime.so`
  files. Voice ASR/TTS, track recognition and local lyrics alignment are
  disabled on Android; `ort` and `sherpa-onnx-sys` are target-gated out for
  `target_os = "android"`, so ONNX Runtime is neither linked nor packaged.
- `sc-audio` and `sc-auth` are vendored from SoundCloud-Core at the commit in
  `vendor/upstream.commit`; see [vendor/README.md](../vendor/README.md) and run
  `scripts/vendor-sync.sh --check` after touching those crates.

## Release signing

Release APKs can be signed automatically in GitHub Actions and locally. The
signing is optional: if no signing values are provided, Gradle builds an
unsigned `app-<abi>-release-unsigned.apk`. If only part of the values is provided,
the build fails with an explicit signing configuration error.

### GitHub Actions secrets

Add these repository or organization secrets in **Settings → Secrets and
variables → Actions** (or with `gh secret set`):

- `ANDROID_KEYSTORE_BASE64` — base64-encoded PKCS12/JKS keystore;
- `ANDROID_KEYSTORE_PASSWORD` — keystore password;
- `ANDROID_KEY_ALIAS` — signing key alias;
- `ANDROID_KEY_PASSWORD` — signing key password.

Create a keystore if needed:

```bash
keytool -genkeypair -v \
  -keystore release.keystore \
  -alias soundcloud \
  -keyalg RSA -keysize 2048 -validity 10000
```

By default `keytool` creates a PKCS12 keystore, where the key password must
match the keystore password. Add `-storetype JKS` if you need different
passwords for the store and the key.

Encode it to one line:

```bash
base64 -w0 release.keystore > release.keystore.b64   # GNU/Linux
# or
openssl base64 -A -in release.keystore -out release.keystore.b64
```

Add the secrets with GitHub CLI:

```bash
gh secret set ANDROID_KEYSTORE_BASE64 < release.keystore.b64
gh secret set ANDROID_KEYSTORE_PASSWORD
gh secret set ANDROID_KEY_ALIAS --body "soundcloud"
gh secret set ANDROID_KEY_PASSWORD
```

The `apk-release` job decodes `ANDROID_KEYSTORE_BASE64` to a temporary file and
sets `ANDROID_KEYSTORE_PATH`; it verifies the resulting APK with `apksigner`
when signing secrets are configured. When secrets are absent, the job builds
unsigned release APKs with a notice in the log. The resulting APKs are uploaded
as the `android-release-apks` workflow artifact.

### Local signed build

```bash
export ANDROID_KEYSTORE_PATH="$PWD/release.keystore"
export ANDROID_KEYSTORE_PASSWORD="..."
export ANDROID_KEY_ALIAS="soundcloud"
export ANDROID_KEY_PASSWORD="..."

./scripts/android-build.sh all
cd android
./gradlew assembleRelease
```

Signed output is written to
`android/app/build/outputs/apk/release/app-<abi>-release.apk`.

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

# Fast iteration: skips the full-graph thin LTO link (`[profile.android-dev]`),
# so rebuilds after a UI/`ui/dist` change take minutes instead of ~20 minutes.
SCD_ANDROID_PROFILE=dev ./scripts/android-build.sh x86_64

cd android
./gradlew assembleDebug --max-workers=2
```

The UI bundle is embedded into `scd-http` with `rust-embed`, so any `ui/dist`
change invalidates `scd-http`, `scd-host` and the final `scd-shell-android` cdylib.
`SCD_ANDROID_PROFILE=dev` keeps `opt-level = 2` but disables LTO for that local
cdylib; release packaging still uses `[profile.release]` with `lto = "thin"`.
The first dev-profile build compiles the whole dependency graph once; after that
a UI-only rebuild on a 2-job machine takes about half the release time (~11 min
vs ~20 min), because codegen of `scd-host` dominates. Kotlin-only changes do not
need a Rust rebuild at all.

`scripts/android-build.sh` accepts `arm64-v8a`, `x86_64` or `all` and invokes
`cargo ndk -P 26` (API 26 matches `minSdk = 26` and makes `libaaudio.so` visible
to the linker). Building by hand requires the static opus environment variables:

```bash
LIBOPUS_STATIC=1 LIBOPUS_NO_PKG=1 \
LIBOPUS_LIB_DIR="$PWD/target/android-opus/arm64-v8a/lib" \
cargo ndk -P 26 -t arm64-v8a -o android/app/src/main/jniLibs \
  build --release -p scd-shell-android --features full-host
```

The split APKs are at `android/app/build/outputs/apk/debug/app-<abi>-debug.apk` (for example `app-x86_64-debug.apk`).

## Smoke run

```bash
adb install -r android/app/build/outputs/apk/debug/app-x86_64-debug.apk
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
