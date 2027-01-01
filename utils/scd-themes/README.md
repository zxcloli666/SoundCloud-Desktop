# scd-themes

Desktop theme manager: syncs and auto-updates the community theme catalog with SHA-256 verification, sanitizes CSS/SVG and rewrites asset URLs, runs an open-ended theme trial that stays until the user keeps or reverts it, verifies applied themes via layout probe and crash sentinel (`<data_dir>/themes/applying`), manages safe-mode/panic toggles, serves custom CSS assets and fonts, and publishes computed CSS variables (`themes.look`). Does not own desktop preferences (`scd-settings`) or detect OS color scheme directly (the shell calls `themes.set_system_scheme`).

## Wire it

- Needs: `sc-app`, `sc-i18n`, `sc-net`, `sc-rpc`, `sc-settings`, `sc-store`, `scd-instance`, `scd-settings`.
- Ports: consumes `sc_app::FilePicker` (`crates/sc-app/src/picker.rs` in Core) via `app.ports().picker`; defines internal `seams::Clock` (default `SystemClock`).
- Module order: register after `sc-store`, `sc-net`, `sc-settings`, `scd-settings`, and `scd-instance`. Call `themes.shutdown()` on exit.

```rust
let themes = scd_themes::register(
    &mut builder,
    scd_themes::ThemesConfig::default(),
    &store,
    net.clone(),
    settings.clone(),
    desktop.clone(),
    instance.clone(),
)?;
```

## Owns

- Slices (9): `themes.catalog`, `themes.installed`, `themes.active`, `themes.trial`, `themes.custom_css`, `themes.css_assets`, `themes.font`, `themes.look`, `themes.error`.
- Event: `themes.notice` (`ThemeNotice`).
- Routes (all shared via `app.share`): `theme_files` (`/m/theme_files/`, immutable), `css_assets` (`/m/css_assets/`, `no-store`), `fonts` (`/m/fonts/`, `no-store`).
- RPC methods (23): `themes.refresh`, `themes.install`, `themes.activate`, `themes.try_start`, `themes.try_keep`, `themes.try_revert`, `themes.deactivate`, `themes.uninstall`, `themes.update`, `themes.rollback`, `themes.set_enabled`, `themes.set_pinned`, `themes.set_auto_update`, `themes.alive`, `themes.mark_reload`, `themes.probe`, `themes.set_system_scheme`, `themes.panic_toggle`, `themes.css_asset_add`, `themes.css_asset_remove`, `themes.font_pick`, `themes.font_remove`, `themes.clear_error`.
- Store doc: `themes` (v1).
- Legacy import: one-time import of `<data_dir>/sc-themes.json` (Zustand).
- Sentinel file: `<data_dir>/themes/applying` (5 s alive freshness).
- No families or streams.

## Runs on its own

- Bus and safe-mode watcher task listening to `instance.safe_mode_requests()`, `settings.desktop`, and `instance.state`.
- Background sync scheduler (when `background_sync` is true): waits `startup_idle` (20 s), refreshes catalog and repairs missing theme files, then loops every 6 h + 0..30 min jitter.
- On-demand timers: sentinel settle timer (8 s after passing probe); theme trials have no countdown and end only on keep/revert.

## Platforms

Desktop only (Windows, macOS, Linux); pure Rust with no OS `cfg` branches. Does not target Android or iOS.

## Test

```sh
cargo test -p scd-themes
```
