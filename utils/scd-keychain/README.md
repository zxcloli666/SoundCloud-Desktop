# scd-keychain

Desktop OS keychain plus automatic `0600` file-vault fallback (`<dir>/keys/`) implementing `sc_chat::KeyStore` and `sc_chat_runtime::Vault` for E2EE chat keys, plus general desktop secrets (`get_secret`/`set_secret`/`delete_secret`). Serializes OS keychain prompts, tracks refusal state (`denied`), supports crash-safe chat DB/key reset plans, migrates roaming Windows enterprise credentials to local-machine persistence, and exposes `keychain.status` and `keychain.*` RPCs. Does not run background tasks or expose raw secrets over RPC.

## Wire it

- Needs: `sc-app`, `sc-chat`, `sc-chat-runtime`, `sc-rpc`.
- Ports implemented:
  - `sc_chat::KeyStore` (`crates/sc-chat/src/contracts/traits.rs` in Core) on `Keychain` and `KeychainHandle`.
  - `sc_chat_runtime::Vault` (`crates/sc-chat-runtime/src/vault.rs` in Core) on `Keychain` and `KeychainHandle`.
  - Defines internal `Vault` trait (`utils/scd-keychain/src/vault.rs`) with `FileVault`, `MemoryVault`, and OS backends.
- Module order: register first in `host/src/modules.rs` (after `scd_chat::home`), before `scd-settings`, `sc-import`, and `sc-chat-app`.

```rust
let keychain = scd_keychain::register(
    &mut builder,
    scd_keychain::KeychainConfig::system("com.soundcloud.desktop", chat_dir, chat_db),
);
```

## Owns

- Slice: `keychain.status` (`KeychainStatus { storage: "os" | "file", denied }`).
- RPC methods (2): `keychain.status`, `keychain.retry` (clears `denied` and returns updated status).
- Files under `config.dir`: `keys/<name>` (`0700` dir / `0600` files on Unix, atomic writes) and markers `keys-stale`, `keys-made`, `keys-resetting`, `keys-reset` (`RESET_RECENT_MS` = 7 days).
- Constants: `CHAT_DIR` (`"chat"` release / `"chat-dev"` debug), `KEYCHAIN_SUFFIX` (`".chat"` / `".chat.dev"`).
- No families, events, streams, routes, or `sc-store` docs.

## Runs on its own

None (all operations are synchronous; `refusals()` exposes a passive `tokio::sync::Notify`).

## Platforms

Desktop only (Windows, macOS, Linux); does not target Android or iOS (other OSes fall back to `MemoryVault`).
- macOS: `apple-native-keyring-store`; classifies Security errors `-128`, `-25293`, `-25308` as `KeychainDenied`.
- Linux: `zbus-secret-service-keyring-store`; classifies `Prompt` as `KeychainDenied`.
- Windows: Win32 `CredReadW`/`CredWriteW`/`CredDeleteW` (`CRED_TYPE_GENERIC`, `CRED_PERSIST_LOCAL_MACHINE`), safely migrating legacy `CRED_PERSIST_ENTERPRISE` entries via `<target>.moving`.

## Test

```sh
cargo test -p scd-keychain
```
