# scd-chat

Desktop chat folder helper and dock layout store: resolves the chat data folder (`DIR = "chat"` in release, `"chat-dev"` in debug), relocates roaming chat data to local storage with same-volume rename or SHA-256-verified cross-volume copy (`home`/`settle`), persists `DockLayout` in `sc-store`, and exposes `chat.dock` and `chat.dock_*` RPCs. Does not implement chat crypto/sync (`sc-chat`, `sc-chat-app`), OS keychains (`scd-keychain`), or an owner-claim RPC (the host updates `DockLayout::claim` from `chat.status`).

## Wire it

- Needs: `sc-app`, `sc-chat`, `sc-chat-app`, `sc-rpc`, `sc-store`, `scd-keychain`.
- Ports: none (defines internal test trait `Disk` with `RealDisk`).
- Module order: call `scd_chat::home(roaming, local)` before `scd_keychain::register` (on Windows pass `Some(local)` to relocate out of Roaming); call `scd_chat::register(&mut builder, &store)` right before `sc_chat_app::register`.

```rust
let chat_dir = scd_chat::home(&roaming_data_dir, local_data_dir.as_deref());
let dock = scd_chat::register(&mut builder, &store)?;
```

## Owns

- Slice: `chat.dock` (`DockLayout { hotkey, dockOpen, dockWidth, tabs, active, owner }`; defaults: `"Alt+KeyC"`, width 360 clamped 320..=480, max 4 tabs).
- RPC methods (6): `chat.dock_hotkey`, `chat.dock_open`, `chat.dock_width`, `chat.dock_show`, `chat.dock_close_tab`, `chat.dock_tabs`.
- Store doc: `chat-dock` (unversioned v1).
- Legacy import: one-time import via `sc_chat_app::legacy_dock(&data_dir)` when `chat-dock.json` does not exist yet.
- Marker file on relocation: `moved-from-roaming` (staging dir `.moving`).
- No families, events, streams, or routes.

## Runs on its own

None (synchronous / RPC-driven; `sc-store` handles debounced disk writes).

## Platforms

Desktop only (Windows, macOS, Linux); does not target Android or iOS. No OS `cfg` branches inside `scd-chat`: `home(roaming, local)` relocates whenever the caller passes `Some(local)` (used by the desktop host on Windows) and returns `roaming.join(DIR)` when `None`.

## Test

```sh
cargo test -p scd-chat
```
