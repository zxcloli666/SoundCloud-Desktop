# scd-opener

Desktop URL, file-reveal, and OS-settings opener implementing `sc_app::Opener` (`SystemOpener`): opens validated external URLs (`http`, `https`, `mailto`, `tel`), opens OS microphone settings, reveals or opens paths confined to canonicalized `roots` (plus `reveal_trusted` for Core ports), and enforces webview `NavigationPolicy` with a single-slot browser-offer flow (`opener.offer`). Does not open arbitrary schemes (`file://`, `javascript:`, `sc://`) or paths outside `roots` via RPC.

## Wire it

- Needs: `sc-app`, `sc-rpc`.
- Ports implemented: `sc_app::Opener` (`crates/sc-app/src/ports.rs` in Core) on `SystemOpener`.
- Module order: construct `Arc::new(SystemOpener::new(config))` before `App::builder(...)` (passing it as `Ports::opener` and including `StorageLocation::active_root()` in `roots`), then call `scd_opener::register(&mut builder, opener)` before `scd-storage` and `scd-diag`.

```rust
use std::sync::Arc;

let opener = Arc::new(scd_opener::SystemOpener::new(scd_opener::OpenerConfig::new(roots)));
let handle = scd_opener::register(&mut builder, opener);
```

## Owns

- Slice: `opener.offer` (`OpenerOffer { url: Option<String> }`).
- RPC methods (5): `opener.reveal`, `opener.open_dir`, `opener.open_settings`, `opener.offer`, `opener.answer`.
- Webview `NavigationPolicy`: allows `app_origin`, optional `dev_origin`, `about:blank`/`about:srcdoc`, and `http://127.0.0.1:<port>/overlay`; offers browser for `http`/`https`/`mailto`/`tel`; blocks all else.
- No families, events, streams, routes, or `sc-store` docs.

## Runs on its own

No persistent tasks or timers. RPC handlers execute OS commands on `spawn_blocking`; Linux `reveal` calls D-Bus `org.freedesktop.FileManager1.ShowItems` on a short-lived thread with a 3 s timeout (falling back to `xdg-open`).

## Platforms

Desktop only (Windows, macOS, Linux); does not target Android or iOS.
- macOS: `open`, `open -R`, `x-apple.systempreferences:com.apple.preference.security?Privacy_Microphone`.
- Windows: `ShellExecuteW("open", ...)`, `explorer.exe /select,"<path>"`, `ms-settings:privacy-microphone`.
- Linux: `xdg-open`, D-Bus `FileManager1.ShowItems` (3 s timeout); `SettingsPage::Microphone` returns error `unsupported`.

## Test

```sh
cargo test -p scd-opener
```
