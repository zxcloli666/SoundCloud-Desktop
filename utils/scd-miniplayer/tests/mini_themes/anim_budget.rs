use std::time::Duration;

use scd_miniplayer::{
    MiniPlayerBuildOptions, MiniPlayerGameLook, MiniPlayerMode, build_miniplayer_scene,
    quantize_anim_elapsed, register_theme_assets, resolve_theme_palette,
};
use scd_native_ui::register_icons;
use scd_paint::{InteractionState, Renderer};
use scd_themes::look::{LookSlice, ResolvedScheme};
use scd_themes::mini_player::load_validated_mini_player;

use crate::fixture::{build_tokens, load_builtin, sample_model};

fn measure_anim_damage_pct(theme_id: &str) -> (f32, Duration) {
    let (look, loaded) = load_builtin(theme_id);
    let model = sample_model(
        &look,
        MiniPlayerMode::Normal,
        MiniPlayerGameLook::Compact,
        true,
    );
    let tokens = build_tokens(&look, &model.font);
    let mut renderer = Renderer::new();
    register_icons(renderer.cache());
    let prefix = format!("dmg:{theme_id}:");
    register_theme_assets(renderer.cache(), &loaded, &prefix);

    let opts = MiniPlayerBuildOptions {
        scale: 2.0,
        theme: Some(&loaded),
        asset_prefix: Some(&prefix),
        ..MiniPlayerBuildOptions::default()
    };
    let (scene, _) = build_miniplayer_scene(&model, &tokens, &opts);
    let pal = resolve_theme_palette(&tokens, &model, Some(&loaded.theme));
    let idle = InteractionState::default();

    let first = renderer
        .render(&scene, &pal, Duration::ZERO, &idle)
        .unwrap();
    assert!(first.changed);

    let next = scene.next_deadline(Duration::ZERO).expect("deadline");
    let tick = renderer
        .render(&scene, &pal, Duration::from_millis(500), &idle)
        .unwrap();
    assert!(tick.changed);
    let dmg = tick.damage.expect("partial damage rect");
    let canvas_area = (scene.size.width * scene.size.height).max(1.0);
    let pct = (dmg.width * dmg.height / canvas_area) * 100.0;
    (pct, next)
}

#[test]
fn bonbon_and_sugar_cloud_animations_repaint_small_partial_rects_at_30fps() {
    let (bonbon_pct, bonbon_step) = measure_anim_damage_pct("bonbon");
    assert!(
        bonbon_pct > 0.1 && bonbon_pct < 12.0,
        "bonbon anim damage {bonbon_pct:.2}% should be small partial rect"
    );
    assert!(
        bonbon_step >= Duration::from_millis(33),
        "bonbon step {:?} must respect 30 fps cap",
        bonbon_step
    );

    let (sugar_pct, sugar_step) = measure_anim_damage_pct("sugar-cloud");
    assert!(
        sugar_pct > 0.05 && sugar_pct < 5.0,
        "sugar-cloud anim damage {sugar_pct:.2}% should be tiny partial rect"
    );
    assert!(
        sugar_step >= Duration::from_millis(33),
        "sugar-cloud step {:?} must respect 30 fps cap",
        sugar_step
    );
}

#[test]
fn fast_theme_animation_cannot_exceed_30fps_cap() {
    let raw = serde_json::to_vec(&serde_json::json!({
        "version": 1,
        "decorOver": [{
            "id": "fast-dot",
            "type": "rect",
            "rect": [10, 10, 8, 8],
            "fill": "#ffffff",
            "animations": [{
                "property": "opacity",
                "durationMs": 200,
                "repeat": "infinite",
                "alternate": true,
                "keyframes": [
                    { "at": 0.0, "value": 0.2 },
                    { "at": 1.0, "value": 1.0 }
                ]
            }]
        }]
    }))
    .unwrap();
    let loaded =
        load_validated_mini_player("fast".to_owned(), "h".to_owned(), 1, &raw, |_| None).unwrap();
    let look = LookSlice {
        scheme: ResolvedScheme::Dark,
        preset: Default::default(),
        perf_mode: scd_settings::PerfMode::Beauty,
        accent: "#ff5500".to_owned(),
        bg: "#14151c".to_owned(),
        from_theme: None,
        vars: Default::default(),
    };
    let model = sample_model(
        &look,
        MiniPlayerMode::Normal,
        MiniPlayerGameLook::Compact,
        true,
    );
    let tokens = build_tokens(&look, &model.font);
    let opts = MiniPlayerBuildOptions {
        scale: 1.0,
        theme: Some(&loaded),
        ..MiniPlayerBuildOptions::default()
    };
    let (scene, _) = build_miniplayer_scene(&model, &tokens, &opts);
    let step = scene.next_deadline(Duration::ZERO).expect("deadline");
    assert!(
        step >= Duration::from_millis(33),
        "step {:?} must be capped at 30 fps",
        step
    );
    assert_eq!(
        quantize_anim_elapsed(Duration::from_millis(250)),
        quantize_anim_elapsed(Duration::from_nanos(233_333_338))
    );
}
