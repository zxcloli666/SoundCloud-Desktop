use std::time::Duration;

use scd_native_ui::{
    ChipAction, ChipRowSpec, IconButtonSpec, MenuRowSpec, MetricAction, MetricRowSpec,
    PillButtonSpec, ProgressTone, RoundPlaySpec, SeekBarSpec, SegmentItem, ThemeMode, ThemeTokens,
    UiIcon, WidgetCtx, badge, chip_row, icon_button, menu_row, metric_row, pill_button,
    register_icons, round_play_button, seek_bar, seek_ratio_from_x, segmented_control, separator,
};
use scd_paint::{AccessibilityRole, InteractionState, LayerId, Rect, Renderer, Scene};

#[test]
fn widgets_render_a11y_and_seek_damage_is_minimal() {
    let tokens = ThemeTokens::default_dark(ThemeMode::Opaque);
    let mut renderer = Renderer::new();
    register_icons(renderer.cache());

    let build_scene = |ratio: f32, cur: &str, focused: Option<&LayerId>| {
        let mut scene = Scene::new(300.0, 260.0, 2.0);
        let mut ctx = WidgetCtx::new(&mut scene, &tokens, focused, true);
        pill_button(
            &mut ctx,
            PillButtonSpec {
                id: "open",
                rect: Rect::new(230.0, 10.0, 56.0, 24.0),
                label: "Open",
                a11y_name: "Open",
                bg: None,
                fg: None,
                border: None,
                font_size: 11.5,
            },
        );
        seek_bar(
            &mut ctx,
            SeekBarSpec {
                id_prefix: "np-seek",
                rail_rect: Rect::new(20.0, 50.0, 260.0, 4.0),
                times_y: 58.0,
                ratio,
                elapsed_text: cur,
                duration_text: "4:18",
                scale_factor: 2.0,
                disabled: false,
                a11y_label: "Seek",
            },
        );
        badge(
            &mut ctx,
            "hq",
            Rect::new(20.0, 82.0, 28.0, 16.0),
            "HQ",
            None,
            None,
        );
        icon_button(
            &mut ctx,
            IconButtonSpec {
                id: "like",
                rect: Rect::new(60.0, 76.0, 28.0, 28.0),
                icon: UiIcon::HeartFilled,
                icon_size: 14.0,
                a11y_name: "Like",
                active: true,
                toggle: Some(true),
                tint_override: None,
            },
        );
        round_play_button(
            &mut ctx,
            RoundPlaySpec {
                id: "play",
                rect: Rect::new(134.0, 74.0, 32.0, 32.0),
                playing: true,
                a11y_name: "Pause",
            },
        );
        separator(&mut ctx, "sep", 14.0, 114.0, 272.0);
        metric_row(
            &mut ctx,
            MetricRowSpec {
                id: "dl",
                rect: Rect::new(6.0, 120.0, 288.0, 40.0),
                icon: UiIcon::Download,
                icon_tint: None,
                title: "Offline downloads",
                value: Some("14 / 20"),
                value_tint: None,
                progress: Some(Some(0.7)),
                tone: ProgressTone::Info,
                clickable: true,
                a11y_name: "Offline downloads",
                action: Some(MetricAction::Close {
                    id: "dl-cancel",
                    a11y_name: "Cancel",
                }),
            },
        );
        chip_row(
            &mut ctx,
            ChipRowSpec {
                id: "sleep",
                rect: Rect::new(6.0, 164.0, 288.0, 28.0),
                icon: UiIcon::Moon,
                icon_tint: None,
                live_dot: None,
                label: "Sleep timer",
                value: Some("24:15"),
                clickable: false,
                a11y_name: "Sleep timer",
                action: Some(ChipAction::Close {
                    id: "sleep-cancel",
                    a11y_name: "Cancel sleep timer",
                }),
            },
        );
        let segs = [
            SegmentItem {
                id: "q-auto",
                label: "Auto",
                width: 40.0,
                active: false,
                disabled: false,
                a11y_name: "Auto",
            },
            SegmentItem {
                id: "q-hq",
                label: "HQ",
                width: 32.0,
                active: true,
                disabled: false,
                a11y_name: "HQ",
            },
            SegmentItem {
                id: "q-uq",
                label: "UQ",
                width: 32.0,
                active: false,
                disabled: true,
                a11y_name: "UQ",
            },
        ];
        segmented_control(&mut ctx, "quality", 160.0, 198.0, 23.0, &segs);
        menu_row(
            &mut ctx,
            MenuRowSpec {
                id: "mini",
                rect: Rect::new(6.0, 226.0, 288.0, 29.0),
                icon: Some(UiIcon::MiniPlayer),
                icon_tint: None,
                label: "Mini player",
                value: None,
                dot: Some(tokens.accent),
                checked: Some(true),
                force_hover: false,
                a11y_name: "Mini player",
            },
        );
        scene
    };

    let focus = LayerId::from("play");
    let scene_a = build_scene(0.40, "1:42", Some(&focus));
    let a11y = scene_a.accessibility_list(Duration::ZERO, &InteractionState::default());
    assert!(
        a11y.iter()
            .any(|n| n.id.as_str() == "np-seek-hit" && n.role == AccessibilityRole::Slider)
    );
    assert!(a11y.iter().any(|n| n.id.as_str() == "q-uq" && n.disabled));
    assert!(
        a11y.iter()
            .any(|n| n.id.as_str() == "mini" && n.checked == Some(true))
    );

    let pal = tokens.to_palette();
    let r1 = renderer
        .render(&scene_a, &pal, Duration::ZERO, &InteractionState::default())
        .unwrap();
    assert!(r1.changed);

    let r_idle = renderer
        .render(&scene_a, &pal, Duration::ZERO, &InteractionState::default())
        .unwrap();
    assert!(!r_idle.changed);

    let scene_b = build_scene(0.42, "1:43", Some(&focus));
    let r2 = renderer
        .render(&scene_b, &pal, Duration::ZERO, &InteractionState::default())
        .unwrap();
    assert!(r2.changed);
    let dmg = r2.damage.expect("seek update must damage");
    assert!(
        dmg.y >= 46.0 && dmg.y + dmg.height <= 76.0,
        "damage was {dmg:?}"
    );
    assert!((seek_ratio_from_x(Rect::new(20.0, 50.0, 260.0, 4.0), 150.0) - 0.5).abs() < 1e-4);
}
