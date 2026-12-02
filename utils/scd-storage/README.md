# scd-storage

Desktop audio cache storage root, relocation with progress, offline fallback, and stale-root sweep.

- Config: `<data_dir>/storage_location.json` (`audio_root`, `stale_roots`, `fallback_roots`), written atomically via unique temp file, `sync_all`, and rename.
- Startup: `StorageLocation::init(cache_dir, data_dir)` resolves the active root (`audio`, `audio_liked`, `audio_incoming`), falls back to `cache_dir` if the configured root is unavailable, and feeds `sc_cache::Roots` plus `scd_opener::OpenerConfig::roots`.
- Sweep: `StorageLocation::sweep_stale_roots()` runs off the startup path, rescues liked audio from stale/fallback roots, cleans cache artifacts (keeping foreign files), and returns `true` when `Cache::refresh_saved` is needed.
- Move: two-pass transfer (`SoundCloud Desktop` subfolder, hardlink or `.part` copy with timestamps preserved, always copies `.audio.meta.json`, rolls back only newly created files), detached from the HTTP request with an RAII busy guard. On Linux, targets inside `/run/user/<uid>/doc/...` fail with `sandboxed`.
- Slice: `storage.location` (`StorageLocationInfo`).
- Event: `storage.relocate_progress` (`StorageRelocateProgress`, throttled to 150 ms).
- RPC: `storage.info`, `storage.pick_folder`, `storage.relocate`, `storage.open_folder`.
