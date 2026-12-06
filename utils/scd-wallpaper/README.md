# scd-wallpaper

Desktop background wallpaper manager under `<cache_dir>/wallpapers`: local file picker and download (50 MiB cap), online search (Wallhaven, Konachan, Safebooru, Pinterest), OS desktop wallpaper following, timed slideshow rotation, and the `/m/wallpapers/<name>` media route. Does not persist wallpaper preferences itself (`scd-settings` owns them and `scd-keychain` holds the Wallhaven API key through `DesktopSettingsHandle`).

## Wire it

- Needs: `sc-app`, `sc-net`, `sc-rpc`, `scd-keychain`, `scd-settings`.
- Ports: consumes `sc_app::FilePicker` (`crates/sc-app/src/picker.rs` in Core) via `app.ports().picker`; defines `DesktopReader` (`utils/scd-wallpaper/src/reader.rs`).
- Module order: register after `sc-net` and `scd-settings`. Call `wallpaper.shutdown()` on exit.

```rust
let wallpaper = scd_wallpaper::register(
    &mut builder,
    scd_wallpaper::WallpaperConfig::system(),
    net.clone(),
    desktop.clone(),
);
```

## Owns

- Slices (2): `wallpaper.state` (`WallpaperState`), `wallpaper.list` (`Vec<WallpaperItem>`).
- Family: `wallpaper_search:` (`WallpaperSearchState`).
- Route: prefix `wallpapers` (`/m/wallpapers/<encoded-name>`, main scope only).
- RPC methods (11): `wallpaper.pick`, `wallpaper.download`, `wallpaper.delete`, `wallpaper.select`, `wallpaper.clear`, `wallpaper.toggle_rotation_item`, `wallpaper.set_rotation`, `wallpaper.next`, `wallpaper.follow_desktop`, `wallpaper.search`, `wallpaper.set_api_key`.
- No events, streams, `sc-store` docs, or legacy imports.

## Runs on its own

Three Tokio tasks spawned on `app.runtime()` and stopped via `WallpaperHandle::shutdown()`:
- Bus watcher listening to `settings.desktop` and `window.state`.
- Desktop-follow poller: polls OS wallpaper every 5 s (`poll_interval`) while following is on and the window is visible.
- Slideshow rotator: rotates every `rotation_minutes.max(1) * 60 s`.
- On-demand `spawn_blocking` file ops (Linux CLI tool calls time out after 3 s).

## Platforms

Desktop only (Windows, macOS, Linux); does not target Android or iOS.
- macOS: `NSWorkspace::desktopImageURLForScreen` on main thread (`on_main_thread`).
- Windows: `SystemParametersInfoW(SPI_GETDESKWALLPAPER)` with `TranscodedWallpaper` fallback.
- Linux: disabled inside Flatpak (`/.flatpak-info`); inspects `XDG_CURRENT_DESKTOP` (KDE Plasma, GNOME/Cinnamon/MATE/etc., Xfce, `awww`/`swww`/`hyprpaper`/`fehbg`) and strips AppImage env vars.

## Test

```sh
cargo test -p scd-wallpaper
```
