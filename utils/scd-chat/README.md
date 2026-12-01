# scd-chat

Desktop side of the chat: folder, Windows relocate, dock document.

- `DIR`: `chat` in release, `chat-dev` in debug, under app data.
- `home(roaming, local)`: on Windows moves the chat folder from roaming to local (rename on one volume, verified copy across volumes, crash-safe); elsewhere returns the app data path. Run it before `scd_keychain::register`.
- `register(app, store)`: dock document `chat-dock` in sc-store, filled once from `sc_chat_app::legacy_dock`, slice `chat.dock` (`DockLayout`).
- rpc: `chat.dock_hotkey`, `chat.dock_open`, `chat.dock_width`, `chat.dock_show`, `chat.dock_close_tab`, `chat.dock_tabs`.

The owner claim is made by the host from `chat.status`; the UI never calls it.
