use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use sc_app::{App, Config, NoPicker, Opener, PortError, Ports, Slice, Window};
use scd_miniplayer::{
    MiniPlayerBuildOptions, MiniPlayerGameLook, MiniPlayerModel, NORMAL_HEIGHT, NORMAL_WIDTH,
    QualityBadge, RepeatMode, RuntimeOverrides, build_miniplayer_scene, format_hotkey_caps,
};
use scd_native_ui::{ThemeMode, ThemeTokens, register_icons};
use scd_paint::{InteractionState, Renderer};
use serde_json::{Value, json};

struct NoopWindow;
impl Window for NoopWindow {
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

struct NoopOpener;
impl Opener for NoopOpener {
    fn open_url(&self, _: &str) -> Result<(), PortError> {
        Ok(())
    }
    fn reveal_path(&self, _: &Path) -> Result<(), PortError> {
        Ok(())
    }
}

struct TestApp {
    app: App,
    _dir: tempfile::TempDir,
    desktop: Slice<Value>,
}

fn build_playing_app() -> TestApp {
    let dir = tempfile::tempdir().expect("tempdir");
    let cfg = Config {
        version: "9.1.0".into(),
        data_dir: dir.path().to_path_buf(),
        cache_dir: dir.path().join("cache"),
    };
    let ports = Ports {
        window: Arc::new(NoopWindow),
        opener: Arc::new(NoopOpener),
        picker: Arc::new(NoPicker),
    };
    let mut b = App::builder(cfg, tokio::runtime::Handle::current(), ports);
    let _ = b.slice("settings.core", json!({ "language": "en" }));
    let _ = b.slice("auth.session", json!({ "logged_in": true }));
    let _ = b.slice("api.hosts", json!({ "offline": false }));
    let desktop = b.slice(
        "settings.desktop",
        json!({
            "mini_player_mode": "normal",
            "mini_player_game_look": "compact",
            "mini_player_game_animations": false,
            "global_hotkeys": {
                "mini_player_click_through": "Control+Alt+Shift+K"
            }
        }),
    );
    let _ = b.slice(
        "player.now",
        json!({
            "track": "soundcloud:tracks:42",
            "playing": true,
            "quality": "hq",
            "rate": 1.0,
            "volume": 78
        }),
    );
    let _ = b.slice(
        "player.deck",
        json!({ "duration": 258.0, "loading": false }),
    );
    let _ = b.slice(
        "player.clock",
        json!({
            "pos": 102.0,
            "at": 1_000_000u64,
            "rate": 1.0,
            "playing": true
        }),
    );
    let _ = b.slice(
        "player.queue",
        json!({
            "tracks": ["soundcloud:tracks:42", "soundcloud:tracks:99"],
            "index": 0,
            "shuffle": false,
            "repeat": "all"
        }),
    );
    let tracks = b.family::<Value>("track:");
    tracks.set(
        "soundcloud:tracks:42",
        json!({
            "title": "Nightcall",
            "user": { "username": "Kavinsky" },
            "duration": 258_000
        }),
    );
    tracks.set(
        "soundcloud:tracks:99",
        json!({
            "title": "Resonance",
            "user": { "username": "HOME" },
            "duration": 212_000
        }),
    );
    let reactions = b.family::<Value>("reaction:");
    reactions.set(
        "soundcloud:tracks:42",
        json!({ "liked": true, "superliked": false, "disliked": false }),
    );
    let _ = b.slice(
        "palette.current",
        json!({ "cover": { "primary": [235, 64, 52] } }),
    );
    TestApp {
        app: b.build(),
        _dir: dir,
        desktop,
    }
}

#[tokio::test]
async fn store_reads_all_miniplayer_slices() {
    let env = build_playing_app();
    let rt = RuntimeOverrides::desktop_default();
    let model = MiniPlayerModel::from_store(env.app.store(), 1_002_000, &rt);
    assert!(model.logged_in);
    assert_eq!(model.volume, 78);
    assert_eq!(model.repeat, RepeatMode::All);
    assert_eq!(model.click_through_hotkey, "Control+Alt+Shift+K");
    let tr = model.track.as_ref().expect("track");
    assert_eq!(tr.title, "Nightcall");
    assert_eq!(tr.artist, "Kavinsky");
    assert!(tr.liked);
    assert_eq!(tr.quality, Some(QualityBadge::Accent("HQ".to_owned())));
    assert!((tr.position_sec - 104.0).abs() < 0.01);
    let up = model.up_next.as_ref().expect("up_next");
    assert_eq!(up.title, "Resonance");
    assert_eq!(up.artist, "HOME");
    assert!(!up.is_loop);
    assert_eq!(
        format_hotkey_caps(&model.click_through_hotkey, false),
        vec!["Ctrl", "Alt", "Shift", "K"]
    );
    assert_eq!(
        format_hotkey_caps(&model.click_through_hotkey, true),
        vec!["⌃", "⌥", "⇧", "K"]
    );
}

#[tokio::test]
async fn game_mode_clock_tick_damages_only_seek_and_paused_does_zero_renders() {
    let env = build_playing_app();
    env.desktop.set(json!({
        "mini_player_mode": "game",
        "mini_player_game_look": "compact",
        "mini_player_game_animations": false
    }));

    let rt = RuntimeOverrides::desktop_default();
    let mut model = MiniPlayerModel::from_store(env.app.store(), 1_000_000, &rt);
    assert!(!model.animations_allowed());

    let tokens = ThemeTokens::default_dark(ThemeMode::Translucent);
    let pal = tokens.to_palette();
    let opts = MiniPlayerBuildOptions::default();
    let mut renderer = Renderer::new();
    register_icons(renderer.cache());

    let (scene1, _) = build_miniplayer_scene(&model, &tokens, &opts);
    assert!(scene1.next_deadline(Duration::ZERO).is_none());
    let r1 = renderer
        .render(&scene1, &pal, Duration::ZERO, &InteractionState::default())
        .expect("render 1");
    assert!(r1.changed);

    if let Some(t) = model.track.as_mut() {
        t.position_sec = 103.0;
    }
    let (scene2, _) = build_miniplayer_scene(&model, &tokens, &opts);
    let r2 = renderer
        .render(&scene2, &pal, Duration::ZERO, &InteractionState::default())
        .expect("render 2");
    assert!(r2.changed);
    let dmg = r2.damage.expect("partial damage rect");
    assert!(dmg.y >= 85.0 && dmg.height <= 32.0, "got {dmg:?}");

    if let Some(t) = model.track.as_mut() {
        t.playing = false;
    }
    let (scene3, _) = build_miniplayer_scene(&model, &tokens, &opts);
    let _ = renderer
        .render(&scene3, &pal, Duration::ZERO, &InteractionState::default())
        .expect("render 3");
    let count_after_pause = renderer.render_count();

    for _ in 0..10 {
        let (scene_idle, _) = build_miniplayer_scene(&model, &tokens, &opts);
        let rep = renderer
            .render(
                &scene_idle,
                &pal,
                Duration::ZERO,
                &InteractionState::default(),
            )
            .expect("idle");
        assert!(!rep.changed);
    }
    assert_eq!(renderer.render_count(), count_after_pause);
}

#[tokio::test]
async fn game_full_look_clock_tick_damages_only_seek_bay() {
    let env = build_playing_app();
    env.desktop.set(json!({
        "mini_player_mode": "game",
        "mini_player_game_look": "full",
        "mini_player_game_animations": false
    }));

    let rt = RuntimeOverrides::desktop_default();
    let mut model = MiniPlayerModel::from_store(env.app.store(), 1_000_000, &rt);
    assert_eq!(model.game_look, MiniPlayerGameLook::Full);
    assert!(!model.animations_allowed());

    let tokens = ThemeTokens::default_dark(ThemeMode::Translucent);
    let pal = tokens.to_palette();
    let opts = MiniPlayerBuildOptions::default();
    let mut renderer = Renderer::new();
    register_icons(renderer.cache());

    let (s1, _) = build_miniplayer_scene(&model, &tokens, &opts);
    assert!(s1.next_deadline(Duration::ZERO).is_none());
    let _ = renderer
        .render(&s1, &pal, Duration::ZERO, &InteractionState::default())
        .expect("render 1");

    if let Some(t) = model.track.as_mut() {
        t.position_sec = 105.0;
    }
    let (s2, _) = build_miniplayer_scene(&model, &tokens, &opts);
    let r2 = renderer
        .render(&s2, &pal, Duration::ZERO, &InteractionState::default())
        .expect("render 2");
    assert!(r2.changed);
    let dmg = r2.damage.expect("damage");
    assert!(
        dmg.y >= 84.0
            && dmg.bottom() <= 160.0
            && (dmg.width * dmg.height) < (NORMAL_WIDTH * NORMAL_HEIGHT * 0.25),
        "got {dmg:?}"
    );
}
