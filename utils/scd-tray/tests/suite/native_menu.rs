use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use sc_app::{App, Config, NoPicker, Opener, PortError, Ports, Slice, Window};
use sc_i18n::Lang;
use scd_native_ui::{ThemeMode, ThemeTokens, register_icons};
use scd_paint::Renderer;
use scd_surface::{A11yAction, KeyCode, Modifiers, PointerButton, SurfaceInput};
use scd_tray::{
    MenuBuildOptions, MenuQuality, MenuStar, NativeMenuAction, NativeMenuController,
    NativeMenuModel, build_menu_scene, is_clock_only_key, is_menu_slice_key, measure_menu_height,
};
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

struct TestSlices {
    app: App,
    _dir: tempfile::TempDir,
    auth: Slice<Value>,
    clock: Slice<Value>,
    pay: Slice<Value>,
}

fn build_playing_app(star_kind: &str) -> TestSlices {
    let dir = tempfile::tempdir().unwrap();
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
    let auth = b.slice(
        "auth.session",
        json!({ "logged_in": true, "premium": star_kind == "active" }),
    );
    let _ = b.slice(
        "player.deck",
        json!({ "duration": 258.0, "can_prev": true, "can_next": true }),
    );
    let _ = b.slice(
        "player.now",
        json!({
            "track": "soundcloud:tracks:42",
            "playing": true,
            "quality": "hq",
            "source": "stream"
        }),
    );
    let clock = b.slice(
        "player.clock",
        json!({ "pos": 102.0, "playing": true, "at": 1_700_000_000_000u64, "rate": 1.0 }),
    );
    let tracks = b.family::<Value>("track:");
    tracks.set(
        "soundcloud:tracks:42",
        json!({
            "urn": "soundcloud:tracks:42",
            "title": "Nightcall",
            "user": { "username": "Kavinsky" },
            "artwork_url": "https://i1.sndcdn.com/artworks-test-t500x500.jpg"
        }),
    );
    let reactions = b.family::<Value>("reaction:");
    reactions.set(
        "soundcloud:tracks:42",
        json!({ "liked": true, "reposted": false }),
    );
    let _ = b.slice(
        "settings.core",
        json!({ "language": "en", "stream_quality": "hq" }),
    );
    let _ = b.slice(
        "tray.status",
        json!({ "available": true, "close_prompt_open": false }),
    );
    let _ = b.slice("miniplayer.status", json!({ "open": true }));
    let _ = b.slice("api.hosts", json!({ "offline": false }));
    let _ = b.slice(
        "app_icon.state",
        json!({ "version": 1, "active": "default" }),
    );
    let pay = b.slice("pay.subscription", star_value(star_kind));
    let _ = b.slice(
        "ui.activity",
        json!({
            "items": [
                { "id": "bulk", "kind": "bulk", "label": "", "current": 14, "total": 20, "progress": 0.7, "can_cancel": true, "route": "/downloads" },
                { "id": "sleep", "kind": "sleep", "label": "", "sleep_kind": "time", "sleep_ends_at": 1_700_001_455_000u64, "can_cancel": true }
            ]
        }),
    );
    TestSlices {
        app: b.build(),
        _dir: dir,
        auth,
        clock,
        pay,
    }
}

fn star_value(kind: &str) -> Value {
    match kind {
        "expired" => {
            json!({ "premium": false, "premium_until": 1_690_000_000i64, "last_ended_at": 1_690_000_000i64, "trial_available": false, "trial_days": 0 })
        }
        "free" => {
            json!({ "premium": false, "premium_until": 0i64, "trial_available": true, "trial_days": 7 })
        }
        _ => {
            json!({ "premium": true, "premium_until": 1_702_592_000i64, "premium_started_at": 1_700_000_000i64, "relink_needed": false, "pending_order": false })
        }
    }
}

#[tokio::test]
async fn store_reader_covers_all_slices_and_states() {
    let fx = build_playing_app("active");
    let model = NativeMenuModel::from_store(fx.app.store(), "9.1.0", 1_700_000_000_000);
    assert!(model.logged_in);
    assert_eq!(model.lang, Lang::En);
    assert!(model.uq_allowed);
    assert_eq!(model.quality, MenuQuality::Hq);
    assert!(model.mini_player_open);
    let np = model.now_playing.as_ref().expect("now playing");
    assert_eq!(np.title, "Nightcall");
    assert_eq!(np.artist, "Kavinsky");
    assert!(np.liked);
    assert_eq!(np.position_sec, 102.0);
    assert_eq!(model.activities.len(), 1);
    assert!(model.sleep.is_some());
    assert!(matches!(model.star, MenuStar::Active { .. }));

    fx.auth.set(json!({ "logged_in": true, "premium": false }));
    fx.pay.set(star_value("expired"));
    let expired = NativeMenuModel::from_store(fx.app.store(), "9.1.0", 1_700_000_000_000);
    assert!(!expired.uq_allowed);
    assert!(matches!(expired.star, MenuStar::Expired));

    fx.auth.set(json!({ "logged_in": true, "premium": true }));
    let auth_only = NativeMenuModel::from_store(fx.app.store(), "9.1.0", 1_700_000_000_000);
    assert!(auth_only.uq_allowed);

    assert!(is_clock_only_key("player.clock"));
    assert!(is_menu_slice_key("player.now"));
    assert!(is_menu_slice_key("miniplayer.status"));
    assert!(is_menu_slice_key("themes.look"));
    assert!(!is_menu_slice_key("unrelated.slice"));
}

#[tokio::test]
async fn idle_renders_zero_times_and_clock_damages_only_seek_strip() {
    let fx = build_playing_app("active");
    let now_ms = 1_700_000_000_000;
    let mut model = NativeMenuModel::from_store(fx.app.store(), "9.1.0", now_ms);
    let tokens = ThemeTokens::default_dark(ThemeMode::Translucent);
    let palette = tokens.to_palette();
    let mut renderer = Renderer::new();
    register_icons(renderer.cache());
    let mut ctrl = NativeMenuController::default();

    let opts = MenuBuildOptions {
        width: 296.0,
        scale: 2.0,
        shell_radius: 16.0,
        ..MenuBuildOptions::default()
    };
    let (scene1, geom1) = build_menu_scene(&model, &tokens, &opts);
    ctrl.sync_geometry(&geom1);
    let r1 = renderer
        .render(&scene1, &palette, Duration::ZERO, ctrl.interaction())
        .unwrap();
    assert!(r1.changed);

    let (scene_idle, _) = build_menu_scene(&model, &tokens, &opts);
    let r_idle = renderer
        .render(&scene_idle, &palette, Duration::ZERO, ctrl.interaction())
        .unwrap();
    assert!(
        !r_idle.changed,
        "identical state must skip rasterization when idle"
    );

    fx.clock
        .set(json!({ "pos": 108.0, "playing": true, "at": now_ms + 6_000, "rate": 1.0 }));
    assert!(model.update_clock_from_store(fx.app.store(), now_ms + 6_000));
    let (scene2, geom2) = build_menu_scene(&model, &tokens, &opts);
    let r2 = renderer
        .render(&scene2, &palette, Duration::ZERO, ctrl.interaction())
        .unwrap();
    assert!(r2.changed);
    let dmg = r2.damage.expect("damage rect on clock change");
    let seek = geom2.seek_rail.expect("seek rail");
    let full_h = measure_menu_height(&model);
    assert!(
        dmg.y >= seek.y - 6.0 && dmg.bottom() <= seek.bottom() + 26.0,
        "clock damage {dmg:?} must stay inside seek + times strip near {seek:?}"
    );
    assert!(
        dmg.height < full_h * 0.15,
        "clock damage height {} must be a small fraction of full height {full_h}",
        dmg.height
    );
}

#[tokio::test]
async fn keyboard_pointer_seek_focus_loss_and_a11y_actions_work() {
    let fx = build_playing_app("active");
    let model = NativeMenuModel::from_store(fx.app.store(), "9.1.0", 1_700_000_000_000);
    let tokens = ThemeTokens::default_dark(ThemeMode::Translucent);
    let opts = MenuBuildOptions {
        width: 296.0,
        scale: 1.0,
        shell_radius: 16.0,
        ..MenuBuildOptions::default()
    };
    let (scene, geom) = build_menu_scene(&model, &tokens, &opts);
    let mut ctrl = NativeMenuController::default();
    ctrl.sync_geometry(&geom);

    let key = |k| SurfaceInput::KeyDown {
        key: k,
        modifiers: Modifiers::default(),
        text: None,
    };
    let (changed, act) = ctrl.handle_input(&scene, &model, &key(KeyCode::ArrowDown));
    assert!(changed && act.is_none() && ctrl.focused().is_some() && ctrl.focus_visible());
    let expected = [
        (key(KeyCode::Enter), NativeMenuAction::OpenApp),
        (key(KeyCode::Escape), NativeMenuAction::Hide),
        (SurfaceInput::Focused(false), NativeMenuAction::Hide),
    ];
    for (ev, want) in expected {
        assert_eq!(ctrl.handle_input(&scene, &model, &ev).1, Some(want));
    }

    let seek = geom.seek_rail.expect("seek rail");
    let (mx, my) = (seek.x + seek.width * 0.5, seek.y + seek.height * 0.5);
    let btn = PointerButton::Left;
    let down = SurfaceInput::PointerDown {
        x: mx,
        y: my,
        button: btn,
    };
    let up = SurfaceInput::PointerUp {
        x: mx,
        y: my,
        button: btn,
    };
    match ctrl.handle_input(&scene, &model, &down).1 {
        Some(NativeMenuAction::Seek(sec)) => assert!((sec - 129.0).abs() < 2.0, "got {sec}"),
        other => panic!("expected Seek, got {other:?}"),
    }
    let _ = ctrl.handle_input(&scene, &model, &up);

    let nodes = scene.accessibility_list(Duration::ZERO, ctrl.interaction());
    let quit = nodes
        .iter()
        .find(|n| n.name.eq_ignore_ascii_case("quit"))
        .expect("quit");
    let (_, quit_act) = ctrl.handle_a11y(&model, &A11yAction::Click(quit.id.clone()));
    assert_eq!(quit_act, Some(NativeMenuAction::Quit));
}
