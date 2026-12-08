mod anim_budget;
mod fixture;

use std::collections::BTreeMap;
use std::time::Duration;

use scd_miniplayer::{
    LayoutVariant, MiniPlayerBuildOptions, MiniPlayerGameLook, MiniPlayerMode, SlotId,
    build_miniplayer_scene, default_game_compact_layout, default_normal_layout,
    register_theme_assets, resolve_theme_palette,
};
use scd_native_ui::register_icons;
use scd_paint::{Color, InteractionState, LayerId, Renderer};
use scd_settings::PerfMode;
use scd_themes::look::{LookSlice, ResolvedScheme};
use scd_themes::mini_player::{
    COMPACT_DEFAULT_RECTS, FULL_DEFAULT_RECTS, MINI_PLAYER_SLOT_NAMES, REQUIRED_SLOTS,
    load_validated_mini_player,
};

use crate::fixture::{build_tokens, load_builtin, render_pixels, sample_model};

#[test]
fn slot_names_required_and_defaults_match_schema() {
    let names: Vec<&str> = SlotId::ALL.iter().map(|s| s.as_str()).collect();
    assert_eq!(names, MINI_PLAYER_SLOT_NAMES);
    let mut required: Vec<&str> = SlotId::ALL
        .iter()
        .filter(|s| s.is_required(LayoutVariant::Normal))
        .map(|s| s.as_str())
        .collect();
    required.sort_unstable();
    let mut expected_req: Vec<&str> = REQUIRED_SLOTS.to_vec();
    expected_req.sort_unstable();
    assert_eq!(required, expected_req);
    let layouts = [
        (default_normal_layout(), FULL_DEFAULT_RECTS),
        (default_game_compact_layout(), COMPACT_DEFAULT_RECTS),
    ];
    for (layout, table) in layouts {
        for &(slot_name, expected) in table {
            let id = SlotId::from_name(slot_name).expect(slot_name);
            let rect = layout
                .slot(id)
                .unwrap_or_else(|| panic!("{slot_name}"))
                .rect;
            assert!((rect.x - expected[0]).abs() < 0.01, "{slot_name}.x");
            assert!((rect.y - expected[1]).abs() < 0.01, "{slot_name}.y");
            assert!((rect.width - expected[2]).abs() < 0.01, "{slot_name}.w");
            assert!((rect.height - expected[3]).abs() < 0.01, "{slot_name}.h");
        }
    }
}

#[test]
fn all_builtin_themes_render_modes_and_play_states() {
    let mut renderer = Renderer::new();
    register_icons(renderer.cache());
    let mut normal_frames: BTreeMap<&str, Vec<u8>> = BTreeMap::new();
    let play_id = LayerId(SlotId::Play.as_str().to_owned());
    let hover = InteractionState {
        hovered: Some(play_id.clone()),
        pressed: None,
    };
    let pressed = InteractionState {
        hovered: Some(play_id.clone()),
        pressed: Some(play_id),
    };

    for id in [
        "bonbon",
        "carbon",
        "midnight",
        "night-flight",
        "sugar-cloud",
    ] {
        let (look, loaded) = load_builtin(id);
        let prefix = format!("t:{id}:");
        register_theme_assets(renderer.cache(), &loaded, &prefix);
        let base = sample_model(
            &look,
            MiniPlayerMode::Normal,
            MiniPlayerGameLook::Compact,
            true,
        );
        let tokens = build_tokens(&look, &base.font);

        let variants = [
            ("normal", base.clone(), InteractionState::default()),
            (
                "game-compact",
                sample_model(
                    &look,
                    MiniPlayerMode::Game,
                    MiniPlayerGameLook::Compact,
                    true,
                ),
                InteractionState::default(),
            ),
            (
                "game-full",
                sample_model(&look, MiniPlayerMode::Game, MiniPlayerGameLook::Full, true),
                InteractionState::default(),
            ),
            ("play-hover", base.clone(), hover.clone()),
            ("play-pressed", base, pressed.clone()),
        ];
        let mut by_variant: BTreeMap<&str, Vec<u8>> = BTreeMap::new();
        for (label, model, state) in variants {
            let opts = MiniPlayerBuildOptions {
                scale: 1.0,
                theme: Some(&loaded),
                asset_prefix: Some(&prefix),
                ..MiniPlayerBuildOptions::default()
            };
            let (scene, _) = build_miniplayer_scene(&model, &tokens, &opts);
            let px = render_pixels(
                &mut renderer,
                &scene,
                &tokens,
                &model,
                Some(&loaded),
                Duration::ZERO,
                &state,
            );
            assert!(px.iter().any(|&b| b != 0), "{id}/{label} rendered empty");
            by_variant.insert(label, px);
        }
        assert_ne!(by_variant["normal"], by_variant["play-hover"], "{id} hover");
        assert_ne!(
            by_variant["play-hover"], by_variant["play-pressed"],
            "{id} pressed"
        );
        normal_frames.insert(id, by_variant.remove("normal").unwrap());
    }
    assert_ne!(normal_frames["bonbon"], normal_frames["carbon"]);
    assert_ne!(normal_frames["midnight"], normal_frames["night-flight"]);
    assert_ne!(normal_frames["bonbon"], normal_frames["sugar-cloud"]);
}

#[test]
fn bonbon_animations_run_in_normal_and_pause_in_game_mode() {
    let (look, loaded) = load_builtin("bonbon");
    let normal_model = sample_model(
        &look,
        MiniPlayerMode::Normal,
        MiniPlayerGameLook::Compact,
        true,
    );
    let tokens = build_tokens(&look, &normal_model.font);
    let mut renderer = Renderer::new();
    register_icons(renderer.cache());
    register_theme_assets(renderer.cache(), &loaded, "anim:");

    let opts = MiniPlayerBuildOptions {
        scale: 1.0,
        theme: Some(&loaded),
        asset_prefix: Some("anim:"),
        ..MiniPlayerBuildOptions::default()
    };
    let (normal_scene, _) = build_miniplayer_scene(&normal_model, &tokens, &opts);
    assert!(normal_scene.next_deadline(Duration::ZERO).is_some());

    let idle = InteractionState::default();
    let f0 = render_pixels(
        &mut renderer,
        &normal_scene,
        &tokens,
        &normal_model,
        Some(&loaded),
        Duration::ZERO,
        &idle,
    );
    let f1 = render_pixels(
        &mut renderer,
        &normal_scene,
        &tokens,
        &normal_model,
        Some(&loaded),
        Duration::from_millis(1200),
        &idle,
    );
    assert_ne!(f0, f1);

    let mut game_paused = sample_model(
        &look,
        MiniPlayerMode::Game,
        MiniPlayerGameLook::Compact,
        false,
    );
    game_paused.game_animations = false;
    let (game_scene, _) = build_miniplayer_scene(&game_paused, &tokens, &opts);
    assert!(game_scene.next_deadline(Duration::ZERO).is_none());

    let pal = resolve_theme_palette(&tokens, &game_paused, Some(&loaded.theme));
    renderer.invalidate();
    assert!(
        renderer
            .render(&game_scene, &pal, Duration::ZERO, &idle)
            .unwrap()
            .changed
    );
    assert!(
        !renderer
            .render(&game_scene, &pal, Duration::from_secs(2), &idle)
            .unwrap()
            .changed
    );

    let mut game_anim = sample_model(&look, MiniPlayerMode::Game, MiniPlayerGameLook::Full, true);
    game_anim.game_animations = true;
    let (game_anim_scene, _) = build_miniplayer_scene(&game_anim, &tokens, &opts);
    assert!(game_anim_scene.next_deadline(Duration::ZERO).is_some());
}

#[test]
fn cover_color_role_tracks_aura_color() {
    let raw = serde_json::to_vec(&serde_json::json!({
        "version": 1,
        "window": { "material": "none", "fill": "cover" }
    }))
    .unwrap();
    let loaded =
        load_validated_mini_player("cov".to_owned(), "h".to_owned(), 1, &raw, |_| None).unwrap();
    let look = LookSlice {
        scheme: ResolvedScheme::Dark,
        preset: Default::default(),
        perf_mode: PerfMode::Beauty,
        accent: "#ff5500".to_owned(),
        bg: "#14151c".to_owned(),
        from_theme: None,
        vars: Default::default(),
    };
    let mut m1 = sample_model(
        &look,
        MiniPlayerMode::Normal,
        MiniPlayerGameLook::Compact,
        false,
    );
    let tokens = build_tokens(&look, &m1.font);
    let mut renderer = Renderer::new();
    register_icons(renderer.cache());
    let opts = MiniPlayerBuildOptions {
        scale: 1.0,
        theme: Some(&loaded),
        ..MiniPlayerBuildOptions::default()
    };
    let idle = InteractionState::default();
    m1.aura_color = Some(Color::rgb(255, 34, 68));
    let (s1, _) = build_miniplayer_scene(&m1, &tokens, &opts);
    let px1 = render_pixels(
        &mut renderer,
        &s1,
        &tokens,
        &m1,
        Some(&loaded),
        Duration::ZERO,
        &idle,
    );

    let mut m2 = m1.clone();
    m2.aura_color = Some(Color::rgb(34, 221, 170));
    let (s2, _) = build_miniplayer_scene(&m2, &tokens, &opts);
    let px2 = render_pixels(
        &mut renderer,
        &s2,
        &tokens,
        &m2,
        Some(&loaded),
        Duration::ZERO,
        &idle,
    );
    assert_ne!(px1, px2);
}
