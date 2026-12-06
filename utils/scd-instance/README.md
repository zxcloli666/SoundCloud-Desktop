# scd-instance

Desktop single-instance lock (`<data_dir>/instance.lock`) and authenticated loopback TCP argument handoff (`<data_dir>/instance.endpoint`), `sc://` URL scheme registration on Windows and Linux, `--no-custom-css` safe-mode tracking in `instance.state`, deep-link dispatch to `OnLink`, and focus/safe-mode signals. Does not register RPCs or `sc-store` docs, raise OS windows itself (shell listens to `focus_requests()` / `instance.focus`), parse deep links (`sc-link`), or register macOS URL schemes (`Info.plist`).

## Wire it

- Needs: `sc-app`.
- Ports: takes `OnLink = Arc<dyn Fn(&str) -> bool + Send + Sync>`.
- Module order: optionally call `scd_instance::acquire(&data_dir, &args)` early (before WebView cache wipe) to exit secondary instances; call `scd_instance::register(&mut builder, config, lock, on_link)` after `sc-link` (so `on_link` forwards to `Link::incoming`) and before `scd-themes` (which listens to `safe_mode_requests()`). Call `instance.shutdown()` on exit.

```rust
let instance = scd_instance::register(
    &mut builder,
    scd_instance::InstanceConfig::system(),
    early_lock,
    Arc::new(move |raw| link.incoming(raw).ok().flatten().is_some()),
)?;
```

## Owns

- Slice: `instance.state` (`InstanceState { safeMode }`).
- Event: `instance.focus` (`()`).
- Broadcast channels on `InstanceHandle`: `focus_requests()`, `safe_mode_requests()` (capacity 32).
- Files in `data_dir`: `instance.lock`, `instance.endpoint` (`{"port", "token"}`, `0600` on Unix, removed on lock drop).
- CLI/scheme constants: `SCHEME = "sc"`, `NO_CUSTOM_CSS_ARG = "--no-custom-css"`, `LOGIN_ARG = "--autostart"`.
- No families, RPC methods, streams, routes, or `sc-store` docs.

## Runs on its own

- Loopback TCP handoff listener task on `app.runtime()` while holding `InstanceLock` (spawns per-connection handler with 2 s read timeout, 64 KiB frame cap, 50 ms accept-error pause); aborted on `shutdown()` or drop.
- Secondary handoff retries for up to 3 s (25 ms step, 1 s connect timeout, 5 s I/O timeout).

## Platforms

Desktop only (Windows, macOS, Linux); does not target Android or iOS.
- macOS: `scheme::register` is a no-op (URL scheme comes from `Info.plist`); runtime URLs enter via `InstanceHandle::open_urls`.
- Windows: writes `HKCU\Software\Classes\<scheme>` (`URL Protocol`, `DefaultIcon`, `shell\open\command`).
- Linux: writes `~/.local/share/applications/<entry_name>-handler.desktop` (prefers `APPIMAGE`) and runs `xdg-mime default` + `update-desktop-database`; skipped inside Flatpak (`/.flatpak-info` or `FLATPAK_ID`).

## Test

```sh
cargo test -p scd-instance
```
