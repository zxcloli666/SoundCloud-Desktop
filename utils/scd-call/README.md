# scd-call

Desktop call-proxy agent supervisor over `call-client`: persists the opt-in flag in `sc-store`, ranks and probes call edge nodes (HRW SHA-256 order plus `/probe?bytes=65536` integrity/stall check), provisions/loads `call_client::IdentityStore`, runs `call_client::run_agent_session` with exponential backoff and `NetEvent` wake-up, exposes `call.state` and `call.*` RPCs, and supplies `state_label()` to `sc-netcheck`. Does not generate `device_id` (owned by `host/src/device.rs` in `call_device.json`), implement the underlying proxy protocol (`call-client`, overlaid in CI), or depend on Tauri.

## Wire it

- Needs: `call-client` (`utils/call/client`), `sc-app`, `sc-auth`, `sc-net`, `sc-rpc`, `sc-store`.
- Ports: none.
- Module order: register after `sc-store`, `sc-net`, and `sc-auth`, and before `sc-netcheck` (pass `call.state_label()` via `CallStateFn`). Call `call.shutdown()` on exit.

```rust
let call = scd_call::register(
    &mut builder,
    &store,
    net.clone(),
    auth.clone(),
    device_id,
    scd_call::CallConfig::system(),
)?;
```

## Owns

- Slice: `call.state` (`CallState { enabled, available, deviceId, status }`).
- RPC methods (3): `call.get`, `call.set_enabled` (`{ enabled }`; disabling without STAR returns error `star_required`, saved `enabled: false` is still honored on boot), `call.device_id`.
- Store doc: `call` (v1, default `enabled: true`).
- Legacy import: one-time import of `<data_dir>/call_enabled.json` when `call.json` does not exist yet in the store root.
- Env vars: `CALL_EDGE_ENDPOINT` (endpoint override), `CALL_POW_DIFFICULTY_BITS` (default 22); origin zone `scnative.dev`.
- Handle method: `CallHandle::state_label()` (`"off"`, `"starting"`, `"connecting"`, `"provisioning"`, `"active"`, `"failed"`).
- No families, events, streams, or routes.

## Runs on its own

- Supervisor Tokio task (spawned on `app.runtime()` when `autostart && enabled` or on `set_enabled(true)`): probes nodes (5 s connect, 20 s deadline, 6 s stall), runs agent session (5000 ms heartbeat), reconnects with exponential backoff (5 s initial doubling up to 300 s, reset when `NetEvent` brings a non-empty call pool), and aborts on toggle or `shutdown()`.

## Platforms

Desktop only (Windows, macOS, Linux); does not target Android or iOS. No OS-specific `cfg` code inside `scd-call` (passes `std::env::consts::OS` to `call_client::ProvisionInput`).

## Test

```sh
cargo test -p scd-call
```
