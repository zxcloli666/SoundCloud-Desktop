# scd-transcode

Desktop implementation of Core's `sc_cache::Transcoder` port backed by `ffmpeg`: acquires a binary (bundled -> system `PATH` -> `ffmpeg-sidecar` download), remuxes or encodes tracks to `.m4a` (256k AAC `+faststart`), probes track duration, detects `libmp3lame`, and exports tagged `.m4a` or `.mp3` files with embedded cover art. Does not register on `sc_app::Builder`, own slices/RPCs/store docs, or call `acquire()` automatically in `new()`.

## Wire it

- Needs: `sc-cache`.
- Ports implemented: `sc_cache::Transcoder` (`crates/sc-cache/src/ports.rs` in Core) on `FfmpegTranscoder`.
- Module order: construct `Arc::new(FfmpegTranscoder::new(cache_dir.join("ffmpeg")))`, spawn `transcoder.acquire()` on the runtime, and pass `Some(transcoder as Arc<dyn Transcoder>)` into `sc_cache::Deps::transcoder`.

```rust
use std::sync::Arc;
use sc_cache::Transcoder;

let transcoder = Arc::new(scd_transcode::FfmpegTranscoder::new(cache_dir.join("ffmpeg")));
let init = transcoder.clone();
runtime.spawn(async move { init.acquire().await });
let port: Arc<dyn Transcoder> = transcoder;
```

## Owns

- Implements `sc_cache::Transcoder` (`state`, `mp3_supported`, `to_m4a`, `probe_duration_ms`, `export`); cleans up sibling temp files after transcode/export.
- No slices, families, RPC methods, events, streams, routes, or `sc-store` docs.

## Runs on its own

None unless called. `acquire()` runs `ffmpeg-sidecar` download on `spawn_blocking`; process spawning retries `ExecutableFileBusy` up to 10 times with 20 ms pauses.

## Platforms

Desktop only (Windows, macOS, Linux); does not target Android or iOS.
- Windows: binary name `ffmpeg.exe`, spawns with `CREATE_NO_WINDOW`.
- macOS and Linux: binary name `ffmpeg`.

## Test

```sh
cargo test -p scd-transcode
```
