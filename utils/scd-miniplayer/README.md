# scd-miniplayer

Native desktop mini-player scene, input controller, localization (7 languages), and per-mode/per-monitor placement store built on `scd-paint` and `scd-native-ui`. Reads in-process `sc_app::Store` slices (`player.now`, `player.deck`, `player.clock`, `player.queue`, `auth.session`, `settings.core`, `settings.desktop`, `miniplayer.status`, `themes.look`, `themes.font`, `themes.active`, `track:*`, `local_track:*`, `reaction:*`) and emits typed `MiniPlayerAction`s executed directly against Rust host modules. Does not own an OS window (`shell/native` hosts it on `scd-surface`) or register RPCs (`host/src/miniplayer.rs` owns `miniplayer.status` and `miniplayer.*` RPCs).

## Wire it

- Needs: `sc-app`, `sc-i18n`, `scd-native-ui`, `scd-paint`, `scd-settings`, `scd-surface`, `scd-themes`, `scd-tray`.
- `host/src/miniplayer.rs` registers slice `miniplayer.status`, `miniplayer.*` RPCs, and broadcasts `MiniPlayerCommand` to `shell/native`; `host/src/miniplayer_actions.rs` executes `MiniPlayerAction` through the same Rust player/library/tray paths as RPC handlers and fetches track waveforms.
- `shell/native/src/miniplayer*.rs` manages the `SurfaceWindow`, subscribes to `Store` changes and a 250 ms clock timer (stopped when paused), resolves theme tokens and covers, drives `MiniPlayerController` + `PositionStore`, and presents incremental damage rects.

```rust
let model = MiniPlayerModel::from_store(store, now_epoch_ms(), &overrides);
let (scene, geom) = build_miniplayer_scene(&model, &tokens, &opts);
controller.sync_geometry(&geom);
let report = renderer.render(&scene, &palette, elapsed, controller.interaction())?;
```

## Owns

- Slots and layouts (`src/slots.rs`): 35 named `SlotId`s (`cover`, `title`, `artist`, `seek`, `time-elapsed`, `time-total`, `shuffle`, `prev`, `play`, `next`, `repeat`, `volume`, `like`, `dislike`, `add-playlist`, `up-next`, `quality-badge`, `game-toggle`, `click-through-toggle`, `open-main`, `close`, `grip`, badges, and empty-state buttons) plus `DecorLayerSpec` and default rects for `LayoutVariant::{Normal, GameCompact, GameFull}` so themes can place and restyle slots via `mini-player.json`.
- Modes and looks (`src/model.rs`):
  - `MiniPlayerMode::Normal` (focusable window, `368x250`) and `MiniPlayerMode::Game` (always on top, no focus, animations paused unless allowed, `GAME` badge).
  - `MiniPlayerGameLook::Compact` (`332x116`, default) and `MiniPlayerGameLook::Full` (`368x250`).
  - Click-through is allowed only in Game mode, cleared on leaving Game mode and never persisted across restarts; renders an on-canvas `CLICK-THROUGH` badge and unlock hotkey hint.
- Settings keys (persisted in `scd-settings` / `settings.desktop`): `miniPlayerMode`, `miniPlayerGameLook`, `miniPlayerGameAnimations`, `miniPlayerOpacity`, `miniPlayerSolid`, plus `globalHotkeys.{miniPlayerToggle,miniPlayerMode,miniPlayerClickThrough}`.
- Direct JSON file (`src/placement.rs`): `<data_dir>/mini_player.json` storing per-mode, per-monitor coordinates with tray-anchor fallback (`scd_tray::anchored`) and monitor-change pull-back (`fit_or_pull_back`).

## Platforms

Desktop only (Windows, macOS, Linux); pure Rust scene/controller logic with platform window behavior delegated to `scd-surface` (normal and non-activating on-top modes, click-through, and GNOME Wayland `on_top_no_focus = false` notice).

## Test and goldens

```sh
cargo test -p scd-miniplayer
cargo run -p scd-miniplayer --example render_miniplayer_goldens -- <out_dir> <mockups_dir> <ui_dist_assets_dir>
```

The golden example writes 15 PNGs and `contact-sheet.png` (normal, game compact/full, click-through en/ru/macOS, nothing playing, long RU title, bonbon theme colors, GNOME Wayland notice) into `<out_dir>`.
