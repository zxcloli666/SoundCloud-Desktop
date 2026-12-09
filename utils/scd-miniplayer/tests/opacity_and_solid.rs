use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use sc_app::{App, Config, NoPicker, Opener, PortError, Ports, Slice, Window};
use scd_miniplayer::{
    MiniPlayerBuildOptions, MiniPlayerModel, RuntimeOverrides, build_miniplayer_scene,
};
use scd_native_ui::{ThemeMode, ThemeTokens, register_icons};
use scd_paint::{ColorRef, InteractionState, Layer, LayerKind, Paint, Renderer, Scene};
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

struct Env {
    app: App,
    desktop: Slice<Value>,
    perf: Slice<Value>,
    _dir: tempfile::TempDir,
}

fn build_env() -> Env {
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
    let _ = b.slice("auth.session", json!({ "loggedIn": true }));
    let _ = b.slice("api.hosts", json!({ "offline": false }));
    let desktop = b.slice(
        "settings.desktop",
        json!({
            "miniPlayerMode": "normal",
            "miniPlayerGameLook": "compact",
            "miniPlayerOpacity": null,
            "miniPlayerSolid": false,
            "perfMode": "beauty"
        }),
    );
    let perf = b.slice("ui.perf", json!({ "trayStockOpacity": 0.55 }));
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
    Env {
        app: b.build(),
        desktop,
        perf,
        _dir: dir,
    }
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

fn stop_alpha(color: &ColorRef) -> u8 {
    match color {
        ColorRef::Solid(c) => c.a,
        other => panic!("expected solid color stop, got {other:?}"),
    }
}

fn chassis_stop_alphas(scene: &Scene) -> (u8, u8) {
    let chassis = find_layer(&scene.layers, "decor-chassis").expect("decor-chassis layer");
    let fill = match &chassis.kind {
        LayerKind::RoundedRect { fill, .. } | LayerKind::Path { fill, .. } => fill,
        other => panic!("unexpected chassis kind: {other:?}"),
    };
    let Paint::LinearGradient(grad) = fill else {
        panic!("expected linear gradient on chassis, got {fill:?}");
    };
    (
        stop_alpha(&grad.stops[0].color),
        stop_alpha(&grad.stops.last().unwrap().color),
    )
}

fn render_backdrop_alpha(model: &MiniPlayerModel, tokens: &ThemeTokens) -> u8 {
    let opts = MiniPlayerBuildOptions::default();
    let (scene, _) = build_miniplayer_scene(model, tokens, &opts);
    let mut renderer = Renderer::new();
    register_icons(renderer.cache());
    renderer
        .render(
            &scene,
            &tokens.to_palette(),
            Duration::ZERO,
            &InteractionState::default(),
        )
        .unwrap();
    let (w, _h) = renderer.dimensions().unwrap();
    let rgba = renderer.premul_rgba().unwrap();
    let idx = (20 * w as usize + 184) * 4;
    rgba[idx + 3]
}

#[tokio::test]
async fn miniplayer_opacity_and_solid_control_effective_alpha_and_rendered_backdrop() {
    let env = build_env();
    let rt = RuntimeOverrides::desktop_default();
    let dark = ThemeTokens::default_dark(ThemeMode::Translucent);
    let mut light = ThemeTokens::default_dark(ThemeMode::Translucent);
    light.is_dark = false;
    let opts = MiniPlayerBuildOptions::default();

    let stock_beauty = MiniPlayerModel::from_store(env.app.store(), 1_000_000, &rt);
    assert_eq!(stock_beauty.opacity, None);
    assert!(!stock_beauty.solid);
    assert!((stock_beauty.effective_alpha() - 0.55).abs() < 1e-4);

    env.perf.set(json!({ "trayStockOpacity": 0.92 }));
    let stock_light_perf = MiniPlayerModel::from_store(env.app.store(), 1_000_000, &rt);
    assert!((stock_light_perf.effective_alpha() - 0.92).abs() < 1e-4);

    env.desktop.set(json!({
        "miniPlayerMode": "normal",
        "miniPlayerOpacity": 0.45,
        "miniPlayerSolid": false
    }));
    let low = MiniPlayerModel::from_store(env.app.store(), 1_000_000, &rt);
    assert_eq!(low.opacity, Some(0.45));
    assert!((low.effective_alpha() - 0.45).abs() < 1e-4);
    let (low_scene, _) = build_miniplayer_scene(&low, &dark, &opts);
    let (low_top, low_bot) = chassis_stop_alphas(&low_scene);
    let low_px = render_backdrop_alpha(&low, &dark);
    assert!(low_top < 255 && low_bot < 255);
    assert!(
        low_px < 200,
        "expected translucent backdrop, got alpha {low_px}"
    );

    env.desktop.set(json!({
        "miniPlayerMode": "normal",
        "miniPlayerOpacity": 0.85,
        "miniPlayerSolid": false
    }));
    let high = MiniPlayerModel::from_store(env.app.store(), 1_000_000, &rt);
    assert_eq!(high.opacity, Some(0.85));
    assert!((high.effective_alpha() - 0.85).abs() < 1e-4);
    let (high_scene, _) = build_miniplayer_scene(&high, &dark, &opts);
    let (high_top, high_bot) = chassis_stop_alphas(&high_scene);
    let high_px = render_backdrop_alpha(&high, &dark);
    assert!(high_top > low_top && high_bot > low_bot);
    assert!(high_px > low_px, "expected alpha {high_px} > {low_px}");

    env.desktop.set(json!({
        "miniPlayerMode": "normal",
        "miniPlayerOpacity": 0.45,
        "miniPlayerSolid": true
    }));
    let solid = MiniPlayerModel::from_store(env.app.store(), 1_000_000, &rt);
    assert!(solid.solid);
    assert_eq!(solid.effective_alpha(), 1.0);
    for tokens in [&dark, &light] {
        let (solid_scene, _) = build_miniplayer_scene(&solid, tokens, &opts);
        let (top_a, bot_a) = chassis_stop_alphas(&solid_scene);
        assert_eq!((top_a, bot_a), (255, 255));
        assert_eq!(render_backdrop_alpha(&solid, tokens), 255);
    }
}
