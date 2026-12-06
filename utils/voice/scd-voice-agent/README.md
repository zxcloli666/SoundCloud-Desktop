# scd-voice-agent

Host-side voice assistant module in the root Desktop workspace: persists config, history, notes, wake stats, and readings in `sc-store`, runs `voice-engine` and `voice-audio` over `sc-audio`, manages model downloads (`voice-models`), integrates global voice hotkeys (`scd-hotkeys`) and headset gestures (`scd-media-keys::HeadsetHook`), checks microphone permissions, executes voice commands with undo and HUD island state, syncs library names, and runs streaming LLM voice-chat sessions with tool calls (`voice-chat` + `sc-api`). Does not implement ASR, TTS, NLU, or resolver kernels itself (those live in the standalone `utils/voice` workspace).

## Wire it

- Needs: `sc-api`, `sc-app`, `sc-app-icon`, `sc-audio`, `sc-auth`, `sc-library`, `sc-model`, `sc-net`, `sc-news`, `sc-player`, `sc-rpc`, `sc-settings`, `sc-store`, `scd-hotkeys`, `scd-media-keys`, `scd-opener`, `scd-settings`, `voice-audio`, `voice-chat`, `voice-engine`, `voice-models`, `voice-nlu`, `voice-resolve`.
- Ports implemented: `scd_media_keys::HeadsetHook` (`utils/scd-media-keys/src/headset.rs`), `voice_engine::{Output, Catalog, Server}`, `voice_models::Fetch`.
- Module order: two-stage wiring:
  1. Call `scd_voice_agent::register(&mut builder, deps)` last in `host/src/modules.rs` (after `sc-api`, `sc-net`, `sc-audio`, `scd-hotkeys`, `scd-media-keys`, `sc-settings`, `scd-settings`).
  2. Call `scd_voice_agent::bind(&app)` after `builder.build()` so `ChatSession`, `Executor`, and library sync can reach all registered modules. Call `voice.shutdown()` on exit.

```rust
let voice = scd_voice_agent::register(&mut builder, scd_voice_agent::VoiceDeps {
    store: store.clone(),
    settings: settings.clone(),
    desktop: desktop.clone(),
    clock: scd_voice_agent::system_clock(),
    host: Some(voice_host),
})?;
let app = builder.build();
scd_voice_agent::bind(&app);
```

## Owns

- Slices (15):
  - Persisted (4): `voice.config`, `voice.history`, `voice.notes`, `voice.wake` (`names` populated by `host::follow` via `Ear::names`).
  - Live (11): `voice.state`, `voice.heard`, `voice.access`, `voice.devices`, `voice.models`, `voice.activation`, `voice.preview`, `voice.island`, `voice.undo`, `voice.reply`, `voice.chat`.
- Family: `voice_model:` (`VoiceModelProgress`).
- Events (2): `voice.level` (`VoiceLevel`), `voice.open_news` (`()`).
- RPC methods (25):
  - Base (5): `voice.patch` (validates hotkey chords with `hotkey_invalid` / `hotkey_duplicate`), `voice.history_clear`, `voice.notes_forget`, `voice.notes_arm` (4 s disarm window), `voice.notes_clear`.
  - Host (20): `voice.start`, `voice.press`, `voice.release`, `voice.stop`, `voice.cancel`, `voice.text`, `voice.answer`, `voice.meter`, `voice.model_download`, `voice.model_cancel`, `voice.model_delete`, `voice.preview`, `voice.preview_stop`, `voice.headset_learn`, `voice.headset_learn_stop`, `voice.mic_access`, `voice.undo`, `voice.island_hold`, `voice.island_close`, `voice.chat_cancel`.
- Store docs (5, unversioned v1): `voice-config`, `voice-history` (cap 60), `voice-notes` (cap 30 x 160 chars), `voice-wake` (24 h window), `voice-readings` (cap 400).
- Legacy import: one-time import of `<data_dir>/sc-voice.json` (`version < 2` enables `llm: true`, drops `wrong` field).
- Dirs: `<data_dir>/voice-models`, `<cache_dir>/voice-phrases`.
- No HTTP routes or binary streams.

## Runs on its own

- Always: hourly wake stats refresh (3600 s) and 4 s `NotesArm` disarm timer.
- With `VoiceHost` running (`setup.run == true`): `voice-engine` threads, `voice-events` thread (throttles `voice.heard` to 100 ms and `voice.level` to 33 ms), hotkey listener task, store bus follower (`voice.config`, `auth.session`), `voice-hotplug` thread (2 s device poll), on-demand `voice-models`/`voice-progress` (150 ms) and `voice-reference`/`voice-speech` threads, island auto-hide timers, and headset learn timers.
- After `bind(&app)`: `voice-exec` thread, library sync task (5 s settle, 24 h idle wakeup), and streaming chat timers (50 ms reply throttle, 30 s answer / 40 s silence timeouts).
- `VoiceHandle::shutdown()` stops all tasks, threads, island, chat, executor, headset/hotkey hooks, and calls `engine.quit(500 ms)`.

## Platforms

Desktop only (Windows, macOS, Linux); does not target Android or iOS. Default hotkey is `Shift+Super+Space` on macOS and `Control+Shift+Space` on Windows/Linux; mic permission prompt dispatches via `on_main_thread` if set; audio capture delegates to `voice-audio`.

## Test

```sh
cargo test -p scd-voice-agent
```
