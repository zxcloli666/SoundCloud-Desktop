# scd-settings

Desktop-only user settings persisted in `sc-store`: themes, wallpaper preferences, close-to-tray behavior, layouts, track columns, pinned playlists and artists, global hotkeys, Discord RPC, OBS, and performance mode, storing the Wallhaven API key in `scd-keychain` and evaluating renderer perf probe reports (`perf.notice`). Does not own cross-platform Core settings (`sc-settings`) or execute side effects of settings (desktop modules watch `settings.desktop`).

## Wire it

- Needs: `sc-app`, `sc-rpc`, `sc-settings`, `sc-store`, `scd-hotkeys`, `scd-keychain`.
- Ports: none (requires `&Store` and `&KeychainHandle`).
- Module order: register right after `scd-keychain` and `sc-settings`, before `scd-boot`, `scd-wallpaper`, `scd-tray`, `scd-themes`, `scd-discord`, `scd-obs`, and `scd-voice-agent`.

```rust
let desktop = scd_settings::register(&mut builder, &store, &keychain)?;
```

## Owns

- Slice: `settings.desktop` (`DesktopSettings`).
- Event: `perf.notice` (`PerfNotice`).
- RPC methods (21): `settings.desktop_patch`, `settings.desktop_reset`, `settings.desktop_set_accent_color`, `settings.desktop_set_bg_primary`, `settings.desktop_set_theme_preset`, `settings.desktop_set_perf_mode`, `settings.desktop_report_perf_probe`, `settings.desktop_reset_theme`, `settings.desktop_toggle_sidebar`, `settings.desktop_set_track_column`, `settings.desktop_pin_playlist`, `settings.desktop_unpin_playlist`, `settings.desktop_rename_pinned_playlist`, `settings.desktop_reorder_pinned_playlists`, `settings.desktop_pin_artist`, `settings.desktop_unpin_artist`, `settings.desktop_refresh_pinned_artist`, `settings.desktop_set_global_hotkey`, `settings.desktop_reset_global_hotkeys`, `settings.desktop_set_layout`, `settings.desktop_reset_layout`.
- Store doc: `desktop-settings` (v2; v1 -> v2 moves plaintext `wallhavenApiKey` into `scd-keychain` under `"wallhaven-api-key"`).
- Legacy import: one-time import of desktop fields from `<data_dir>/sc-settings.json` (v27 via `sc_settings::legacy::load_v27`).
- No families, streams, or routes.

## Runs on its own

None beyond the underlying `sc-store` writer loop (500 ms throttle).

## Platforms

Desktop only (Windows, macOS, Linux); does not target Android or iOS. On Linux (`cfg!(target_os = "linux")`), `settings.desktop_report_perf_probe` skips the software-GPU auto-light fallback.

## Test

```sh
cargo test -p scd-settings
```
