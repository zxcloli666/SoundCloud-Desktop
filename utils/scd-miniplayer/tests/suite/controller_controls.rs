use std::path::Path;
use std::sync::Arc;

use sc_app::{App, Config, NoPicker, Opener, PortError, Ports, Window};
use scd_miniplayer::{
    MiniPlayerAction, MiniPlayerBuildOptions, MiniPlayerController, MiniPlayerModel,
    RuntimeOverrides, SlotId, build_miniplayer_scene,
};
use scd_native_ui::{ThemeMode, ThemeTokens};
use scd_paint::{Layer, LayerKind, Rect, Scene};
use scd_surface::{PointerButton, SurfaceInput};
use serde_json::{Value, json};

struct NoopPorts;

impl Window for NoopPorts {
    fn minimize(&self) -> Result<(), PortError> {
        Ok(())
    }
    fn toggle_maximize(&self) -> Result<(), PortError> {
        Ok(())
    }
    fn close(&self) -> Result<(), PortError> {
        Ok(())
    }
    fn start_drag(&self) -> Result<(), PortError> {
        Ok(())
    }
    fn set_fullscreen(&self, _: bool) -> Result<(), PortError> {
        Ok(())
    }
    fn is_fullscreen(&self) -> Result<bool, PortError> {
        Ok(false)
    }
}

impl Opener for NoopPorts {
    fn open_url(&self, _: &str) -> Result<(), PortError> {
        Ok(())
    }
    fn reveal_path(&self, _: &Path) -> Result<(), PortError> {
        Ok(())
    }
}

fn build_app() -> (App, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let cfg = Config {
        version: "9.1.0".into(),
        data_dir: dir.path().to_path_buf(),
        cache_dir: dir.path().join("cache"),
    };
    let noop = Arc::new(NoopPorts);
    let ports = Ports {
        window: noop.clone(),
        opener: noop,
        picker: Arc::new(NoPicker),
    };
    let mut b = App::builder(cfg, tokio::runtime::Handle::current(), ports);
    let _ = b.slice("settings.core", json!({ "language": "en" }));
    let _ = b.slice("auth.session", json!({ "logged_in": true }));
    let _ = b.slice("api.hosts", json!({ "offline": false }));
    let _ = b.slice("settings.desktop", json!({ "mini_player_mode": "normal" }));
    let _ = b.slice(
        "player.now",
        json!({ "track": "soundcloud:tracks:42", "playing": true, "rate": 1.0, "volume": 60 }),
    );
    let _ = b.slice(
        "player.deck",
        json!({ "duration": 200.0, "loading": false }),
    );
    let _ = b.slice(
        "player.clock",
        json!({ "pos": 40.0, "at": 1_000_000u64, "rate": 1.0, "playing": true }),
    );
    let _ = b.slice(
        "player.queue",
        json!({
            "tracks": ["soundcloud:tracks:42", "soundcloud:tracks:99"],
            "index": 0,
            "shuffle": false,
            "repeat": "off"
        }),
    );
    let tracks = b.family::<Value>("track:");
    tracks.set(
        "soundcloud:tracks:42",
        json!({ "title": "Nightcall", "user": { "username": "Kavinsky" }, "duration": 200_000 }),
    );
    tracks.set(
        "soundcloud:tracks:99",
        json!({ "title": "Resonance", "user": { "username": "HOME" }, "duration": 180_000 }),
    );
    let reactions = b.family::<Value>("reaction:");
    reactions.set(
        "soundcloud:tracks:42",
        json!({ "liked": false, "superliked": false, "disliked": false }),
    );
    (b.build(), dir)
}

fn find_layer<'a>(layers: &'a [Layer], id: &str) -> Option<&'a Layer> {
    for layer in layers {
        if layer.id.as_str() == id {
            return Some(layer);
        }
        if let LayerKind::Group { children, .. } = &layer.kind
            && let Some(found) = find_layer(children, id)
        {
            return Some(found);
        }
    }
    None
}

fn layer_rect(scene: &Scene, id: &str) -> Rect {
    find_layer(&scene.layers, id)
        .unwrap_or_else(|| panic!("missing layer {id}"))
        .local_bounds()
}

fn click_layer(
    ctl: &mut MiniPlayerController,
    scene: &Scene,
    model: &MiniPlayerModel,
    slot: SlotId,
) -> Option<MiniPlayerAction> {
    let rect = layer_rect(scene, slot.as_str());
    let (x, y) = (rect.x + rect.width * 0.5, rect.y + rect.height * 0.5);
    ctl.handle_input(
        scene,
        model,
        &SurfaceInput::PointerDown {
            x,
            y,
            button: PointerButton::Left,
        },
    );
    ctl.handle_input(
        scene,
        model,
        &SurfaceInput::PointerUp {
            x,
            y,
            button: PointerButton::Left,
        },
    )
    .1
}

#[tokio::test]
async fn miniplayer_controller_emits_every_track_control_action_from_pointer_input() {
    let (app, _dir) = build_app();
    let rt = RuntimeOverrides::desktop_default();
    let model = MiniPlayerModel::from_store(app.store(), 1_000_000, &rt);
    let tokens = ThemeTokens::default_dark(ThemeMode::Translucent);
    let (scene, geom) = build_miniplayer_scene(&model, &tokens, &MiniPlayerBuildOptions::default());
    let mut ctl = MiniPlayerController::default();
    ctl.sync_geometry(&geom);

    let seek_rect = geom.seek_rect.expect("seek rect");
    let (sx, sy) = (
        seek_rect.x + seek_rect.width * 0.5,
        seek_rect.y + seek_rect.height * 0.5,
    );
    let (_, seek_act) = ctl.handle_input(
        &scene,
        &model,
        &SurfaceInput::PointerDown {
            x: sx,
            y: sy,
            button: PointerButton::Left,
        },
    );
    let Some(MiniPlayerAction::Seek(pos)) = seek_act else {
        panic!("expected Seek, got {seek_act:?}");
    };
    assert!((pos - 100.0).abs() < 5.0, "unexpected seek {pos}");
    ctl.handle_input(
        &scene,
        &model,
        &SurfaceInput::PointerUp {
            x: sx,
            y: sy,
            button: PointerButton::Left,
        },
    );

    let vol_bay = geom.volume_bay.expect("volume bay");
    let (_, vol_act) = ctl.handle_input(
        &scene,
        &model,
        &SurfaceInput::Wheel {
            x: vol_bay.x + vol_bay.width * 0.5,
            y: vol_bay.y + vol_bay.height * 0.5,
            delta_x: 0.0,
            delta_y: 1.0,
        },
    );
    assert_eq!(vol_act, Some(MiniPlayerAction::SetVolume(65)));

    assert_eq!(
        click_layer(&mut ctl, &scene, &model, SlotId::Prev),
        Some(MiniPlayerAction::Prev)
    );
    assert_eq!(
        click_layer(&mut ctl, &scene, &model, SlotId::Next),
        Some(MiniPlayerAction::Next)
    );
    assert_eq!(
        click_layer(&mut ctl, &scene, &model, SlotId::Shuffle),
        Some(MiniPlayerAction::ToggleShuffle)
    );
    assert_eq!(
        click_layer(&mut ctl, &scene, &model, SlotId::Repeat),
        Some(MiniPlayerAction::ToggleRepeat)
    );
    assert_eq!(
        click_layer(&mut ctl, &scene, &model, SlotId::Like),
        Some(MiniPlayerAction::ToggleLike {
            urn: "soundcloud:tracks:42".into(),
            on: true,
        })
    );
    assert_eq!(
        click_layer(&mut ctl, &scene, &model, SlotId::Dislike),
        Some(MiniPlayerAction::ToggleDislike {
            urn: "soundcloud:tracks:42".into(),
            on: true,
        })
    );
    assert_eq!(
        click_layer(&mut ctl, &scene, &model, SlotId::AddPlaylist),
        Some(MiniPlayerAction::OpenPlaylistPicker {
            urn: "soundcloud:tracks:42".into(),
        })
    );
}

#[tokio::test]
async fn miniplayer_game_modes_and_click_through_unlock_emit_expected_actions() {
    let (app, _dir) = build_app();
    let tokens = ThemeTokens::default_dark(ThemeMode::Translucent);
    let mut ctl = MiniPlayerController::default();

    let mut game_compact =
        MiniPlayerModel::from_store(app.store(), 1_000_000, &RuntimeOverrides::desktop_default());
    game_compact.mode = scd_miniplayer::MiniPlayerMode::Game;
    game_compact.game_look = scd_miniplayer::MiniPlayerGameLook::Compact;
    let (compact_scene, compact_geom) =
        build_miniplayer_scene(&game_compact, &tokens, &MiniPlayerBuildOptions::default());
    ctl.sync_geometry(&compact_geom);

    assert_eq!(
        click_layer(&mut ctl, &compact_scene, &game_compact, SlotId::Play),
        Some(MiniPlayerAction::TogglePlay)
    );
    assert_eq!(
        click_layer(&mut ctl, &compact_scene, &game_compact, SlotId::Prev),
        Some(MiniPlayerAction::Prev)
    );
    assert_eq!(
        click_layer(&mut ctl, &compact_scene, &game_compact, SlotId::Next),
        Some(MiniPlayerAction::Next)
    );
    assert_eq!(
        click_layer(&mut ctl, &compact_scene, &game_compact, SlotId::Like),
        Some(MiniPlayerAction::ToggleLike {
            urn: "soundcloud:tracks:42".into(),
            on: true,
        })
    );
    assert_eq!(
        click_layer(
            &mut ctl,
            &compact_scene,
            &game_compact,
            SlotId::ClickThroughToggle
        ),
        Some(MiniPlayerAction::EnableClickThrough)
    );
    assert_eq!(
        click_layer(&mut ctl, &compact_scene, &game_compact, SlotId::GameToggle),
        Some(MiniPlayerAction::ToggleGameMode)
    );
    assert_eq!(
        click_layer(&mut ctl, &compact_scene, &game_compact, SlotId::Close),
        Some(MiniPlayerAction::Close)
    );

    let mut locked = game_compact.clone();
    locked.click_through = true;
    let (locked_scene, locked_geom) =
        build_miniplayer_scene(&locked, &tokens, &MiniPlayerBuildOptions::default());
    ctl.sync_geometry(&locked_geom);
    assert_eq!(
        click_layer(&mut ctl, &locked_scene, &locked, SlotId::Play),
        None
    );

    ctl.sync_geometry(&compact_geom);
    assert_eq!(
        click_layer(&mut ctl, &compact_scene, &game_compact, SlotId::Play),
        Some(MiniPlayerAction::TogglePlay)
    );
}
