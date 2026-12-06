# scd-obs

Desktop OBS overlay server and now-playing text file writer synced with `sc-player`, `sc-settings`, and `scd-settings`: serves an optional loopback HTTP/SSE overlay (`127.0.0.1:<obs_port>`) and atomically updates the user-configured `.txt` file. Does not own OBS settings (`scd-settings`), register RPCs or `sc-app` routes, or call `app.provide` on `ObsHandle`.

## Wire it

- Needs: `sc-app`, `sc-i18n`, `sc-local`, `sc-model`, `sc-net`, `sc-player`, `sc-settings`, `scd-settings`.
- Ports: defines `Covers` (`utils/scd-obs/src/cover.rs`, default `NetCovers(Net)`).
- Module order: register after `sc-net`, `sc_player::bind`, `sc-settings`, and `scd-settings` (host keeps the returned `ObsHandle` and calls `shutdown()` on exit).

```rust
let obs = scd_obs::register(
    &mut builder,
    scd_obs::ObsConfig::system(),
    net.clone(),
    player.clone(),
    settings.clone(),
    desktop.clone(),
);
```

## Owns

- Slice: `obs.status` (`ObsStatus`).
- Standalone Axum HTTP server on `127.0.0.1:<port>` (when `obs_enabled && obs_server`): `GET /`, `GET /overlay`, `GET /np.json`, `GET /np.txt`, `GET /cover`, `GET /events` (SSE).
- Atomic `.txt` now-playing file at user-configured path (cleared on disable or shutdown).
- No families, RPC methods, events, streams, `sc-app` routes, or `sc-store` docs.

## Runs on its own

Started unless `ObsConfig::disabled()` is used:
- Follower task watching `player.now`, `player.clock`, `settings.desktop`, and `settings.core` on the app bus.
- Runner task writing the atomic `.txt` file and starting/stopping the standalone Axum server (2 s graceful stop wait before abort).

## Platforms

Desktop only (Windows, macOS, Linux); pure Rust/Tokio/Axum with no OS `cfg` branches. Does not target Android or iOS.

## Test

```sh
cargo test -p scd-obs
```
