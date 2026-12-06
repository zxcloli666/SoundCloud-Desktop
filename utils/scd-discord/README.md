# scd-discord

Desktop Discord Rich Presence (`ActivityType::Listening`, `CLIENT_ID = "1431978756687265872"`) synced with `sc-player`, `sc-settings`, `scd-settings`, and externally pushed lyric/room-party updates: formats localized labels via `sc-i18n`, upscales SoundCloud artwork URLs to `-t500x500`, enforces Discord rate limits, and publishes `discord.status`. Does not own Discord preferences (`scd-settings`), fetch lyrics (`sc-lyrics`) or rooms (`sc-rooms`), register RPCs, or call `app.provide` on `DiscordHandle`.

## Wire it

- Needs: `sc-app`, `sc-i18n`, `sc-local`, `sc-model`, `sc-player`, `sc-settings`, `scd-settings`.
- Ports: defines `PresenceDriver` (`utils/scd-discord/src/driver.rs`, default `SystemDriver` via `discord-rich-presence` IPC).
- Module order: register after `sc_player::bind`, `sc-settings`, and `scd-settings` (host keeps the returned `DiscordHandle`, pushes `set_lyric`/`set_party`, and calls `shutdown()` on exit).

```rust
let discord = scd_discord::register(
    &mut builder,
    scd_discord::DiscordConfig::system(),
    player.clone(),
    settings.clone(),
    desktop.clone(),
);
```

## Owns

- Slice: `discord.status` (`DiscordStatus`: `idle` | `connected` | `unavailable`).
- No families, RPC methods, events, streams, routes, or `sc-store` docs.

## Runs on its own

Started unless `DiscordConfig::disabled()` is used:
- Follower Tokio task on `app.runtime()`: watches `player.now`, `player.clock`, `settings.desktop`, `settings.core`, lyric, party, and status channels.
- Dedicated OS thread `scd-discord` (single-threaded Tokio runtime for blocking IPC): 300 ms input debounce, 15 s heartbeat refresh, rate limiter (5 updates per 20 s), reconnect backoff 2 s doubling up to 60 s, 2 s shutdown join wait.

## Platforms

Desktop only (Windows, macOS, Linux); does not target Android or iOS. No OS `cfg` branches inside `scd-discord` (relies on `discord-rich-presence` Windows named pipe / macOS & Linux Unix IPC).

## Test

```sh
cargo test -p scd-discord
```
