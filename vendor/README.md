# Vendored SoundCloud-Core crates

The desktop workspace normally consumes `sc-audio` and `sc-auth` from
[SoundCloud-Core](https://github.com/zxcloli666/SoundCloud-Core) (`branch = "main"`).
The root `Cargo.toml` redirects only these two crates to `vendor/` through
`[patch."https://github.com/zxcloli666/SoundCloud-Core"]` because they carry
Desktop-specific fixes that are not part of the upstream workspace crates yet.

## Pinned upstream

- Repository: `https://github.com/zxcloli666/SoundCloud-Core`
- Commit: `f7c82211e397e6c2749b0d424b7375d2ef802241`
- The same commit is recorded in `vendor/upstream.commit` and must match the
  `SoundCloud-Core` source entry in `Cargo.lock` after dependency updates.

## Why these crates are patched

The local files are listed in `vendor/local-files.txt` and are preserved by the
update script. Everything else in `vendor/sc-audio` and `vendor/sc-auth` should
remain byte-identical to the pinned upstream commit.

- `vendor/sc-audio`:
  - `Cargo.toml` is standalone (`edition`/`license`/`repository` are literal
    instead of workspace-inherited) because it is compiled from a `[patch]` path.
    It pulls the upstream `sc-dsp`, `sc-audio-diag` and `sc-byte-stream` crates
    from the same Core git source because sibling path dependencies are not
    vendored.
  - `src/engine/deferred.rs` keeps the live player gain unchanged when deferred
    analysis arrives, so a track does not suddenly get quieter after playback
    starts.
  - `src/output/sink.rs` uses a buffer-duration latency estimate on Android
    because cpal's AAudio backend reports callback/playback timestamps from
    different clocks.
  - `src/engine/settings.rs`, `src/master/mod.rs`, `src/master/render.rs` and
    `src/master/tests.rs` add focus ducking for Android playback so music fades
    while other apps play audio or notifications.
- `vendor/sc-auth`:
  - `Cargo.toml` is standalone, uses workspace git dependencies for the other
    Core crates and adds `scd-android-secret` for Android Keystore storage.
  - `src/stored.rs` adds the Android Keystore token vault, migration from legacy
    plaintext JSON, logout/delete verification and unit tests with a fake vault.
  - `src/auth.rs`, `src/account.rs`, `src/premium.rs`, `src/rpc.rs` make session
    storage failures explicit (`Result`) and keep premium/logout/delete state in
    sync with the vault.
- Upstream `sc-auth/tests` are intentionally not vendored; Desktop keeps unit
  tests in `vendor/sc-auth/src/stored.rs` and contract tests in `host/tests`.

## Updating

Run the sync script from the repository root:

```bash
# Verify that non-overlay files match the pinned upstream commit.
scripts/vendor-sync.sh --check

# Update to a newer SoundCloud-Core commit.
scripts/vendor-sync.sh <full-40-char-commit>
```

The script resolves the upstream source from `SCD_CORE_DIR` (for local Core
checkout) or the Cargo git checkout/fetch cache, copies the upstream crates
(`sc-auth` omits upstream `tests/`), restores the files listed in
`vendor/local-files.txt`, and updates `vendor/upstream.commit`. When bumping the
upstream commit:

1. Run `scripts/vendor-sync.sh <commit>`.
2. Update the workspace dependencies / `Cargo.lock` as usual and refresh
   `vendor/local-files.txt` if a local patch was added, removed or landed
   upstream.
3. Review `git diff -- vendor/` and run `scripts/vendor-sync.sh --check` plus the
   Rust test suite.
