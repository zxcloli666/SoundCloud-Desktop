use sc_i18n::Lang;
use scd_miniplayer::{
    GAME_COMPACT_HEIGHT, GAME_COMPACT_WIDTH, LayoutVariant, MiniPlayerAction,
    MiniPlayerBuildOptions, MiniPlayerController, MiniPlayerGameLook, MiniPlayerLayout,
    MiniPlayerMode, MiniPlayerModel, MiniTrack, MonitorRect, NORMAL_HEIGHT, NORMAL_WIDTH,
    PositionStore, QualityBadge, RepeatMode, SlotId, UpNextTrack, build_miniplayer_scene,
    fallback_waveform_bars, i18n,
};
use scd_native_ui::{ThemeMode, ThemeTokens};
use scd_settings::{InterfaceFont, PerfMode};
use scd_surface::{KeyCode, Modifiers, PointerButton, SurfaceInput};
use scd_themes::fonts::FontSlice;
use scd_themes::look::{LookSlice, ResolvedScheme};
use scd_tray::{Point, Screen, TrayAnchor};

fn sample_model() -> MiniPlayerModel {
    MiniPlayerModel {
        lang: Lang::En,
        logged_in: true,
        offline: false,
        mode: MiniPlayerMode::Normal,
        game_look: MiniPlayerGameLook::Compact,
        game_animations: false,
        click_through: false,
        hide_click_through_border: false,
        click_through_hotkey: "Control+Alt+Shift+K".into(),
        on_top_available: true,
        on_top_unavailable_reason: None,
        show_remaining: false,
        shuffle: false,
        repeat: RepeatMode::All,
        volume: 78,
        volume_boost_200: false,
        karaoke_enabled: false,
        lyric_line: None,
        track: Some(MiniTrack {
            urn: "soundcloud:tracks:42".into(),
            title: "Nightcall".into(),
            artist: "Kavinsky".into(),
            cover_url: None,
            is_local: false,
            playing: true,
            loading: false,
            liked: true,
            superliked: false,
            disliked: false,
            position_sec: 102.0,
            duration_sec: 258.0,
            rate: 1.0,
            ab_loop: None,
            quality: Some(QualityBadge::Accent("HQ".into())),
            waveform_bars: fallback_waveform_bars("soundcloud:tracks:42", 48),
        }),
        up_next: Some(UpNextTrack {
            urn: "soundcloud:tracks:99".into(),
            title: "Resonance".into(),
            artist: "HOME".into(),
            cover_url: None,
            is_loop: false,
            queue_index: Some(1),
        }),
        up_next_count: 1,
        aura_color: None,
        aura_secondary: None,
        opacity: None,
        stock_opacity: 0.80,
        solid: false,
        perf_mode: PerfMode::Beauty,
        look: LookSlice {
            scheme: ResolvedScheme::Dark,
            preset: Default::default(),
            perf_mode: Default::default(),
            accent: "#ff5500".into(),
            bg: "#08080a".into(),
            from_theme: None,
            vars: Default::default(),
        },
        font: FontSlice {
            font: InterfaceFont::System,
            family: String::new(),
            stack: String::new(),
            custom_name: String::new(),
            custom_file: String::new(),
            custom_url: None,
            overridden_by_theme: None,
        },
        active_theme_id: None,
    }
}

#[test]
fn controller_handles_drag_clickthrough_no_blur_hide_and_controls() {
    let mut model = sample_model();
    let tokens = ThemeTokens::default_dark(ThemeMode::Translucent);
    let (scene, geom) = build_miniplayer_scene(&model, &tokens, &MiniPlayerBuildOptions::default());

    let mut ctl = MiniPlayerController::default();
    ctl.sync_geometry(&geom);

    let (_, blur_act) = ctl.handle_input(&scene, &model, &SurfaceInput::Focused(false));
    assert!(blur_act.is_none());

    let (_, drag_act) = ctl.handle_input(
        &scene,
        &model,
        &SurfaceInput::PointerDown {
            x: 184.0,
            y: 20.0,
            button: PointerButton::Left,
        },
    );
    assert_eq!(drag_act, Some(MiniPlayerAction::StartWindowDrag));

    let _ = ctl.handle_input(
        &scene,
        &model,
        &SurfaceInput::PointerDown {
            x: 102.0,
            y: 177.0,
            button: PointerButton::Left,
        },
    );
    let (_, play_act) = ctl.handle_input(
        &scene,
        &model,
        &SurfaceInput::PointerUp {
            x: 102.0,
            y: 177.0,
            button: PointerButton::Left,
        },
    );
    assert_eq!(play_act, Some(MiniPlayerAction::TogglePlay));

    let (_, key_act) = ctl.handle_input(
        &scene,
        &model,
        &SurfaceInput::KeyDown {
            key: KeyCode::Char('g'),
            text: None,
            modifiers: Modifiers::default(),
        },
    );
    assert_eq!(key_act, Some(MiniPlayerAction::ToggleGameMode));

    model.mode = MiniPlayerMode::Game;
    model.click_through = true;
    let (ct_scene, ct_geom) =
        build_miniplayer_scene(&model, &tokens, &MiniPlayerBuildOptions::default());
    ctl.sync_geometry(&ct_geom);
    let (_, ct_act) = ctl.handle_input(
        &ct_scene,
        &model,
        &SurfaceInput::PointerDown {
            x: 184.0,
            y: 20.0,
            button: PointerButton::Left,
        },
    );
    assert!(ct_act.is_none());
}

#[test]
fn position_store_remembers_per_mode_and_monitor_and_pulls_back() {
    let dir = tempfile::tempdir().expect("tempdir");
    let primary = MonitorRect::from_screen(
        "built-in:1920x1080",
        Screen {
            x: 0.0,
            y: 0.0,
            width: 1920.0,
            height: 1080.0,
            scale: 1.0,
        },
        true,
    );
    let secondary = MonitorRect::from_screen(
        "external:2560x1440",
        Screen {
            x: 1920.0,
            y: 0.0,
            width: 2560.0,
            height: 1440.0,
            scale: 1.0,
        },
        false,
    );
    let two = [primary.clone(), secondary.clone()];
    let anchor = TrayAnchor {
        cursor_x: Some(1800.0),
        cursor_y: Some(20.0),
        rect: None,
    };

    let mut store = PositionStore::load(dir.path());
    let first = store
        .place_for_show(MiniPlayerMode::Normal, (368.0, 250.0), &anchor, &two)
        .expect("first placement");
    assert!(first.x >= 0 && first.y >= 0);

    store.record_move(MiniPlayerMode::Normal, Point { x: 2200, y: 120 }, &two);
    assert_eq!(
        store.place_for_show(MiniPlayerMode::Game, (300.0, 100.0), &anchor, &two),
        Some(Point { x: 2200, y: 120 })
    );
    store.record_move(MiniPlayerMode::Game, Point { x: 40, y: 40 }, &two);
    assert_eq!(
        store.place_for_show(MiniPlayerMode::Normal, (368.0, 250.0), &anchor, &two),
        Some(Point { x: 40, y: 40 })
    );
    store.persist();

    let mut reloaded = PositionStore::load(dir.path());
    assert_eq!(
        reloaded.place_for_show(MiniPlayerMode::Normal, (368.0, 250.0), &anchor, &two),
        Some(Point { x: 40, y: 40 })
    );
    assert_eq!(
        reloaded.place_for_show(MiniPlayerMode::Game, (332.0, 116.0), &anchor, &two),
        Some(Point { x: 40, y: 40 })
    );

    reloaded.record_move(MiniPlayerMode::Normal, Point { x: 2200, y: 120 }, &two);
    let one = [primary];
    let pulled = reloaded
        .place_for_show(MiniPlayerMode::Normal, (368.0, 250.0), &anchor, &one)
        .expect("pulled back");
    assert!(pulled.x + 368 <= 1920 && pulled.x >= 0);
    assert!(pulled.y + 250 <= 1080 && pulled.y >= 0);
    assert_eq!(
        reloaded.pull_back_on_monitor_change(Point { x: 2300, y: 100 }, (1920.0, 1080.0), &one),
        Some(Point { x: 0, y: 0 })
    );
}

#[test]
fn all_seven_locales_have_complete_keys() {
    let en = i18n::all_keys(Lang::En);
    assert!(!en.is_empty());
    for lang in Lang::ALL {
        let table = i18n::all_keys(lang);
        for key in en.keys() {
            let val = table.get(key).map(String::as_str).unwrap_or("");
            assert!(!val.trim().is_empty(), "missing {key} in {lang:?}");
        }
    }
}

#[test]
fn required_slots_cannot_be_hidden_by_override() {
    let mut layout = MiniPlayerLayout::for_variant(LayoutVariant::Normal);
    assert_eq!(layout.size.width, NORMAL_WIDTH);
    assert_eq!(layout.size.height, NORMAL_HEIGHT);
    layout.apply_override(SlotId::Play, None, Some(false), None);
    assert!(layout.slot(SlotId::Play).is_some());
    layout.apply_override(SlotId::Grip, None, Some(false), None);
    assert!(layout.slot(SlotId::Grip).is_none());

    let compact = MiniPlayerLayout::for_variant(LayoutVariant::GameCompact);
    assert_eq!(compact.size.width, GAME_COMPACT_WIDTH);
    assert_eq!(compact.size.height, GAME_COMPACT_HEIGHT);
    assert!(compact.slot(SlotId::GameBadge).is_some());
}

#[test]
fn karaoke_line_and_hide_click_through_border_and_volume_boost_work() {
    let mut model = sample_model();
    model.karaoke_enabled = true;
    model.lyric_line = Some("I'm giving you a night call".into());
    model.mode = MiniPlayerMode::Game;
    model.click_through = true;
    model.hide_click_through_border = true;
    model.volume_boost_200 = true;
    model.volume = 180;
    assert_eq!(model.max_volume(), 200);

    let tokens = ThemeTokens::default_dark(ThemeMode::Translucent);
    let (scene, _) = build_miniplayer_scene(&model, &tokens, &MiniPlayerBuildOptions::default());
    assert!(!scene.layers.iter().any(|l| l.id.as_str() == "decor-ct-rim"));
    assert!(scene.layers.iter().any(|l| {
        l.id.as_str() == SlotId::Artist.as_str()
            && matches!(&l.kind, scd_paint::LayerKind::Text(t) if t.text == "I'm giving you a night call")
    }));
}
