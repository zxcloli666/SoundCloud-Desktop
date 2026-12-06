# utils/voice

Standalone Cargo workspace holding the local voice engine crates used by [`scd-voice-agent`](scd-voice-agent/README.md). `scd-voice-agent` itself is a member of the root Desktop workspace, not this workspace.

## Crates

| Crate | What it is |
|---|---|
| `voice-audio` | Microphone capture, audio device listing/routing, acoustic echo cancellation (`webrtc` feature), echo gate, and mic permissions |
| `voice-chat` | Voice LLM chat request body builder, caps, SSE parser, and `ChatEvent` wire types |
| `voice-engine` | Core voice pipeline coordinator: wake/hotword detection, listening loop, gesture handling, catalog/server traits, and TTS output |
| `voice-g2p` | English and Russian grapheme-to-phoneme and number-to-words conversion for Kokoro TTS |
| `voice-models` | Model manifest, SHA-256 verification, locking, progress tracking, and cancellation over a `Fetch` trait |
| `voice-nlu` | Offline command normalization, intent parsing, entity/number extraction, and repair rules |
| `voice-qwen` | Local Qwen inference process launcher, streaming wire protocol, and `fake-qwen` test binary |
| `voice-resolve` | Fuzzy spoken-entity matching and scoring against catalog and user library aliases |
| `voice-speech` | 16 kHz resampling, WAV I/O, and sherpa-onnx streaming/batch speech recognition |
| `voice-tts` | Kokoro TTS synthesis over sherpa-onnx |

`qwen-engine/` holds the native C++/CMake build scripts for the optional local Qwen binary.

## Platforms

Desktop only (Windows, macOS, Linux); mobile apps do not include voice.

## Test

```sh
cargo test --manifest-path utils/voice/Cargo.toml --workspace
```
