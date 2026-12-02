# scd-voice-agent

Host side of the voice assistant. Phase 1: config, persistence, slices, rpc. Part of the root workspace; the engine crates in `utils/voice` keep their own workspace.

## Owns

- Config v2 (`VoiceConfig`), defaults, merge and normalize, voices table. Default language follows the app language, once, on first start.
- Hotkey check on every patch: `hotkey_invalid` (message: the chord problem) and `hotkey_duplicate` (message: the global action that owns the key, only while global hotkeys are on).
- sc-store docs: `voice-config`, `voice-history` (60 rows), `voice-notes` (30 x 160), `voice-wake` (24 h), `voice-readings` (400).
- One-time import of the old `sc-voice.json` when `voice-config` does not exist yet. The old file is only read. `version < 2` sets `llm: true`, the `wrong` row field is dropped, bad rows are skipped, caps apply.

## Slices

`voice.config` (config plus derived `gender`), `voice.history`, `voice.notes`, `voice.wake` (`names` stays empty until the engine lands, `falseToday`, 24 `hours`; refreshed hourly). A slice is written only when its value changes.

## Rpc

`voice.patch` (typed `VoicePatch`, returns the config), `voice.history_clear`, `voice.notes_forget {index}`, `voice.notes_arm` (arms forget-all for 4 s in `voice.chat.disarmUntil`), `voice.notes_clear` (clears notes and disarms).

## Register

`register(app, VoiceDeps { store, settings, desktop, clock })` goes last in the host. `VoiceHandle::shutdown` stops the hourly refresh.
