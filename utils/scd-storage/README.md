# scd-storage

Desktop audio cache storage root manager: resolves the active cache root (`audio`, `audio_liked`, `audio_incoming`) with offline fallback to `cache_dir`, relocates cached audio to a new folder with progress events and rollback of newly created files, and sweeps stale/fallback roots while rescuing liked tracks. Does not manage track downloads or eviction (`sc-cache`), does not switch the active root live without a restart (`pending_path` takes effect on the next `init`), and does not call `sweep_stale_roots()` automatically.

## Wire it

- Needs: `sc-app`, `sc-cache`, `sc-rpc`, `scd-opener`.
- Ports: consumes `sc_app::FilePicker` (`crates/sc-app/src/picker.rs` in Core) via `app.ports().picker` for `storage.pick_folder`, and `scd_opener::OpenerHandle` for `storage.open_folder`.
- Module order: call `StorageLocation::init(&cache_dir, &data_dir)` before `App::builder(...)` (pass `location.active_root()` into `OpenerConfig::roots` and `location.roots()` into `sc_cache::Deps::roots`); call `scd_storage::register(&mut builder, location, opener_handle)` after `scd_opener::register`; spawn `location.sweep_stale_roots()` off the startup path after `sc_cache::register` and call `cache.refresh_saved()` when it returns `true`.

```rust
let location = Arc::new(scd_storage::StorageLocation::init(&cache_dir, &data_dir));
let storage = scd_storage::register(&mut builder, location.clone(), opener_handle);
```

## Owns

- Slice: `storage.location` (`StorageLocationInfo`).
- Event: `storage.relocate_progress` (`StorageRelocateProgress`, throttled to 150 ms).
- RPC methods (4): `storage.info`, `storage.pick_folder`, `storage.relocate` (error codes `busy`, `missing`, `same`, `nested`, `not_writable`, `no_space`, `sandboxed`, `failed`), `storage.open_folder`.
- Direct JSON file (not `sc-store`): `<data_dir>/storage_location.json` (`audio_root`, `stale_roots`, `fallback_roots`, atomic write).
- Transfer behavior: two-pass transfer into a `SoundCloud Desktop` subfolder, hardlinking new files when possible (including `.audio.meta.json` if not yet present at destination) and falling back to `.part` copy with timestamps preserved; pass 2 skips `.audio.meta.json` if bytes match.
- No families, streams, routes, or `sc-store` docs.

## Runs on its own

No persistent tasks or timers. `storage.relocate` spawns a detached `spawn_blocking` worker with an RAII busy guard and 150 ms progress throttling; `storage.open_folder` runs `opener.open_dir` on `spawn_blocking`.

## Platforms

Desktop only (Windows, macOS, Linux); does not target Android or iOS.
- Linux: rejects Flatpak document portal paths (`/run/user/<uid>/doc/...`) with error `sandboxed`.
- Windows and macOS: portal path check is a no-op.

## Test

```sh
cargo test -p scd-storage
```
