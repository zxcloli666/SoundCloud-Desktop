# sc-audio

Standalone audio playback engine for the SoundCloud apps: decode via symphonia/rodio/audiopus (Ogg Opus), loudness normalization, silence-edge skip, 10-band EQ with APO/Peace/graphic preset import and export, speed/pitch, effects chain, crossfade, 64-bin FFT spectrum analyser, secondary `Preview` player, `Master` voice duck/speech/echo-reference mixer, and cpal/pactl output routing. Does not register with `sc-app`, manage queues (`sc-player`), own EQ state persistence (`sc-sound`), or handle OS media keys (`scd-media-keys`).

## Wire it

- Needs: no other workspace crates.
- Ports: none.
- Module order: start `Engine::start(config)` and `builder.provide(engine.clone())` before `sc_player::bind` and `sc_sound::register`.

```rust
use sc_audio::{Engine, EngineConfig, Input, LoadOptions};

let engine = Engine::start(EngineConfig {
    cache_dir: Some(cache_dir.join("audio-normalization")),
    silent: false,
});
let mut events = engine.subscribe();
engine.load(Input::Path(path), LoadOptions::default()).await?;
engine.set_volume(0.5);
engine.seek(42.0)?;
```

## Owns

- Broadcast channels:
  - `engine.subscribe()` -> `Event::{Loaded, Playing, Paused, Stopped, Seeked, Ended, LeadSkipped, DeviceLost, DeviceRestored, DefaultOutputChanged, Error}` (no position ticks; read `position()`, `duration()`, `is_playing()`, `playback_rate()`, `pitch_ratio()`, `is_crossfading()`, `has_track()`).
  - `engine.subscribe_spectrum()` -> 64-bin `Arc<[f32]>` frames while at least one receiver lives (`spectrum_running()`).
  - `engine.preview().subscribe()` -> `PreviewEvent::Ended { generation }` (plus `play`, `stop`, `pause`, `set_volume`, `position_ms`).
- Analysis cache files under `EngineConfig.cache_dir` (when `LoadOptions::cache_key` is set): `<sha256(key)>.gain` (v3 loudness gain) and `<sha256(key)>.silence` (v1 silence-edge scan).
- Helpers: `master()` (duck, speech, echo reference), `eq::{import, export, auto_preamp, decode}`, `simulate_outputs` / `simulate_default_output` for silent test runs.
- Seeks and track reloads after an output switch or device restore run one at a time: the last seek that returned `Ok` wins; a seek whose track was stopped or replaced meanwhile returns `NoTrack` or `Superseded`.
- No `sc-app` slices, families, RPC methods, routes, or `sc-store` docs.

## Runs on its own

- `audio-output` OS thread: drives the cpal `DeviceSink` or silent fallback; reconnect backoff starts at 500 ms and doubles up to 10 s within 30 s.
- `audio-silent-output` OS thread: drains silent mixers every 20 ms whenever no hardware sink is open or `silent: true`.
- `audio-supervisor` OS thread: ticks every 100 ms for track end, A-B loop jumps, silence lead/tail skips, preview ticks, and stall detection (2000 ms threshold, 10 s cooldown).
- `audio-default-output` OS thread (when `!silent`): runs `pactl subscribe` on Linux (falling back to 2 s polling) or polls cpal default output every 2 s elsewhere.
- `audio-fft` OS thread: runs only while a `subscribe_spectrum()` receiver exists, emitting every 33 ms (~30 Hz).
- On-demand OS threads: `audio-crossfade` (20 ms step, up to 12 s) and `silence-scan` per track when skip-silence is enabled.
- Windows only: persistent `audio-cpal` OS thread serializing cpal host queries and device opens.

## Platforms

- Builds on Windows, macOS, Linux, Android, and iOS; no mobile Rust ports required.
- Linux: uses `pactl` sinks and `pactl subscribe` (falling back to cpal), falls back to `pipewire`/`pulse` drivers, and requests a 4096-frame buffer.
- Windows: serializes cpal calls on `audio-cpal` and clamps >2-channel devices to stereo.
- Android and iOS: `audiopus` builds libopus with autotools on Unix hosts; CI `cargo check` points `OPUS_LIB_DIR` at an empty directory, while real mobile app builds must supply a target-compiled libopus.

## Test

```sh
cargo test -p sc-audio
```
