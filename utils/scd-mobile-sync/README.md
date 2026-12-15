# scd-mobile-sync

Sandboxed Lua 5.4 runner for client-side mobile sync with Ed25519 signed bundle verification (`CONTRACT = 1`, `SERIAL_FLOOR = 10_000_000_000`, monotonic serial store), universal SSRF guard, declarative WebView close rules (including `PostMessageRule` cookie handoff without exposing cookie values to Lua or logs), and `tao` + `wry` visible window host.

## Wire it

- Registered in `host/src/mobile_sync.rs`, watching `library.sync`, `library.owned`, and `link.mobile` through `ui_gate::run_projection`.
- Native window host lives in `shell/native/src/shell_state.rs` (`WindowHost` with profile under `data_dir/mobile-sync-webview`) bridged through `TaoWindowPort` and `UserEvent::MobileSync`.
- Public verifying keys come from build-time `option_env!("MOBILE_SYNC_BUNDLE_KEYS")` (GitHub secret `MOBILE_SYNC_BUNDLE_KEYS`, format `kid:base64_pubkey,...`), overridable in dev via env `MOBILE_SYNC_BUNDLE_KEYS`.

## Owns

- State slice `desktop.mobile_sync` (`MobileSyncState` / `MobileSyncPhase`) and RPC methods `mobile_sync.{start,done,cancel,dismiss}`.
- Monotonic serial file `mobile_sync_serial.txt` inside `data_dir`.
- Persistent WebView profile directory `data_dir/mobile-sync-webview`.

## Bundle signing and sources

- Production Lua script and host allowlists live in `Backend/api/mobile-sync/` (`like_sync.lua`, `like_sync.hosts`, `like_sync.pages`).
- Backend builds automatically sign `/app/mobile-sync/bundle.json` inside `Backend/api/Dockerfile` using BuildKit secret `mobile_sync_bundle_key` (from `SoundCloud-Backend` GitHub secret `MOBILE_SYNC_BUNDLE_SIGNING_KEY`).
- Offline helper CLI in this crate:

```sh
cargo run -p scd-mobile-sync --bin sign_bundle -- keygen --kid k1
cargo run -p scd-mobile-sync --bin sign_bundle -- sign --key "$KEY" --kid k1 --allowed-hosts api-mobile.soundcloud.com,geo.captcha-delivery.com --page-hosts api-mobile.soundcloud.com,geo.captcha-delivery.com --script utils/scd-mobile-sync/examples/like_sync.lua
```

## Test

```sh
cargo test -p scd-mobile-sync --all-targets
```
