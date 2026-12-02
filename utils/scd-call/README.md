# scd-call

Desktop call proxy agent on top of `call-client`: opt-in flag, node HRW ordering, `/probe` inspector, supervisor, and RPC.

- State doc: `state/call.json` via `sc-store`, imported once from legacy `call_enabled.json` (legacy file kept untouched); defaults to `enabled: true`.
- Device id: owned by `host/src/device.rs` (`call_device.json`), shared with `sc-pay` and passed into `scd_call::register`.
- Slice: `call.state` (`CallState { enabled, available, deviceId, status }`).
- RPC: `call.get`, `call.set_enabled`, `call.device_id`.
- Disabling (`call.set_enabled(false)`) requires STAR (`auth.premium()`) and returns `star_required` otherwise; a saved `enabled: false` is still honored on boot.
- `CallHandle::state_label()` feeds `sc-netcheck` (`"off"`, `"starting"`, `"connecting"`, `"provisioning"`, `"active"`, `"failed"`).
