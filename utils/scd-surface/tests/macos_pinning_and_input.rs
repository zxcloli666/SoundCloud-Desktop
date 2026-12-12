#[cfg(not(target_os = "macos"))]
fn main() {}

#[cfg(target_os = "macos")]
fn main() {
    macos::run();
}

#[cfg(target_os = "macos")]
mod macos {
    use std::time::{Duration, Instant};

    use objc2::rc::Retained;
    use objc2::runtime::AnyClass;
    use objc2_app_kit::{
        NSApplication, NSEvent, NSEventModifierFlags, NSEventType, NSPopUpMenuWindowLevel,
        NSStatusWindowLevel, NSWindow, NSWindowCollectionBehavior,
    };
    use objc2_core_foundation::CGPoint;
    use objc2_foundation::{MainThreadMarker, NSObjectProtocol, NSString};
    use scd_paint::{
        AccessibilityInfo, AccessibilityRole, Color, InteractionState, Layer, LayerId, LayerKind,
        Paint, Rect, Scene,
    };
    use scd_surface::tao::event::{Event, StartCause};
    use scd_surface::tao::event_loop::{ControlFlow, EventLoop, EventLoopBuilder};
    use scd_surface::tao::platform::macos::{ActivationPolicy, EventLoopExtMacOS};
    use scd_surface::tao::platform::run_return::EventLoopExtRunReturn;
    use scd_surface::{
        KeyCode, SurfaceConfig, SurfaceEvent, SurfaceInput, SurfaceWindow, WindowMaterial,
        WindowMode, apply_input_to_scene,
    };

    pub fn run() {
        let mtm = MainThreadMarker::new().expect("harness-free test runs on main thread");
        let mut event_loop = EventLoopBuilder::<SurfaceEvent>::with_user_event().build();
        event_loop.set_activation_policy(ActivationPolicy::Accessory);
        event_loop.set_activate_ignoring_other_apps(false);

        pinned_normal_and_game_modes_hold_status_level_and_spaces_flags(&mut event_loop, mtm);
        println!("test pinned_normal_and_game_modes_hold_status_level_and_spaces_flags ... ok");

        mouse_clicks_and_keys_work_in_normal_game_and_after_click_through_unlock(
            &mut event_loop,
            mtm,
        );
        println!(
            "test mouse_clicks_and_keys_work_in_normal_game_and_after_click_through_unlock ... ok"
        );
    }

    fn expected_behavior() -> NSWindowCollectionBehavior {
        NSWindowCollectionBehavior::CanJoinAllSpaces
            | NSWindowCollectionBehavior::FullScreenAuxiliary
            | NSWindowCollectionBehavior::Stationary
            | NSWindowCollectionBehavior::IgnoresCycle
    }

    fn find_overlay_panel(mtm: MainThreadMarker) -> Retained<NSWindow> {
        let cls = AnyClass::get(c"ScdSurfaceOverlayPanel").expect("ScdSurfaceOverlayPanel class");
        let app = NSApplication::sharedApplication(mtm);
        app.windows()
            .into_iter()
            .find(|w| w.isKindOfClass(cls) && w.isVisible())
            .expect("visible ScdSurfaceOverlayPanel window")
    }

    fn assert_pinned(panel: &NSWindow, allow_key: bool, click_through: bool) {
        assert!(panel.isVisible(), "panel must be visible");
        assert_eq!(panel.level(), NSStatusWindowLevel);
        assert!(panel.level() < NSPopUpMenuWindowLevel);
        assert!(
            panel.collectionBehavior().contains(expected_behavior()),
            "missing pinned collectionBehavior bits: {:?}",
            panel.collectionBehavior()
        );
        assert!(!panel.hidesOnDeactivate());
        assert!(!panel.canHide());
        assert_eq!(panel.canBecomeKeyWindow(), allow_key);
        assert!(!panel.canBecomeMainWindow());
        assert_eq!(panel.ignoresMouseEvents(), click_through);
    }

    fn pump(event_loop: &mut EventLoop<SurfaceEvent>, ms: u64) -> Vec<SurfaceInput> {
        let mut inputs = Vec::new();
        let stop_at = Instant::now() + Duration::from_millis(ms);
        event_loop.run_return(|event, _, control_flow| {
            *control_flow = ControlFlow::WaitUntil(stop_at);
            match event {
                Event::UserEvent(SurfaceEvent::Input(inp)) => inputs.push(inp),
                Event::NewEvents(StartCause::ResumeTimeReached { .. })
                | Event::MainEventsCleared
                    if Instant::now() >= stop_at =>
                {
                    *control_flow = ControlFlow::Exit;
                }
                _ => {}
            }
        });
        inputs
    }

    fn send_click(panel: &NSWindow, x: f64, top_y: f64) {
        let h = panel.frame().size.height;
        let pt = CGPoint::new(x, h - top_y);
        let num = panel.windowNumber();
        let down = NSEvent::mouseEventWithType_location_modifierFlags_timestamp_windowNumber_context_eventNumber_clickCount_pressure(
            NSEventType::LeftMouseDown,
            pt,
            NSEventModifierFlags::empty(),
            0.0,
            num,
            None,
            1,
            1,
            1.0,
        )
        .expect("mouse down");
        let up = NSEvent::mouseEventWithType_location_modifierFlags_timestamp_windowNumber_context_eventNumber_clickCount_pressure(
            NSEventType::LeftMouseUp,
            pt,
            NSEventModifierFlags::empty(),
            0.01,
            num,
            None,
            2,
            1,
            0.0,
        )
        .expect("mouse up");
        panel.sendEvent(&down);
        panel.sendEvent(&up);
    }

    fn send_key_g(panel: &NSWindow) {
        let chars = NSString::from_str("g");
        let ev = NSEvent::keyEventWithType_location_modifierFlags_timestamp_windowNumber_context_characters_charactersIgnoringModifiers_isARepeat_keyCode(
            NSEventType::KeyDown,
            CGPoint::ZERO,
            NSEventModifierFlags::empty(),
            0.0,
            panel.windowNumber(),
            None,
            &chars,
            &chars,
            false,
            5,
        )
        .expect("key down");
        panel.sendEvent(&ev);
    }

    fn buttons_scene(width: f32, height: f32, entries: &[(&str, Rect)]) -> Scene {
        let mut scene = Scene::new(width, height, 2.0);
        for &(id, rect) in entries {
            scene.layers.push(
                Layer::new(
                    id,
                    LayerKind::Rect {
                        rect,
                        fill: Paint::solid(Color::WHITE),
                        border: None,
                    },
                )
                .with_interactive(AccessibilityInfo::new(AccessibilityRole::Button, id)),
            );
        }
        scene
    }

    fn collect_clicks(scene: &Scene, inputs: &[SurfaceInput]) -> Vec<LayerId> {
        let mut state = InteractionState::default();
        let mut clicked = Vec::new();
        for inp in inputs {
            let out = apply_input_to_scene(scene, Duration::ZERO, &mut state, inp);
            if let Some(id) = out.clicked {
                clicked.push(id);
            }
        }
        clicked
    }

    fn click_rect(
        event_loop: &mut EventLoop<SurfaceEvent>,
        panel: &NSWindow,
        scene: &Scene,
        rect: Rect,
    ) -> Vec<LayerId> {
        send_click(
            panel,
            f64::from(rect.x + rect.width * 0.5),
            f64::from(rect.y + rect.height * 0.5),
        );
        let inputs = pump(event_loop, 25);
        collect_clicks(scene, &inputs)
    }

    fn pinned_normal_and_game_modes_hold_status_level_and_spaces_flags(
        event_loop: &mut EventLoop<SurfaceEvent>,
        mtm: MainThreadMarker,
    ) {
        let proxy = event_loop.create_proxy();
        let cfg = SurfaceConfig {
            title: "scd-pin-test".into(),
            width: 368.0,
            height: 250.0,
            position: Some((120.0, 120.0)),
            mode: WindowMode::Normal,
            material: WindowMaterial::Vibrancy,
            always_on_top: true,
            skip_taskbar: true,
            visible: true,
            ..SurfaceConfig::default()
        };
        let mut surface = SurfaceWindow::new(event_loop, proxy, cfg).expect("surface create");
        let _ = pump(event_loop, 30);

        let panel = find_overlay_panel(mtm);
        assert!(surface.uses_manual_drag());
        assert_pinned(&panel, true, false);

        surface.set_visible(false);
        assert!(!panel.isVisible());
        surface.set_visible(true);
        assert_pinned(&panel, true, false);

        surface.set_material(WindowMaterial::None).unwrap();
        assert_pinned(&panel, true, false);
        surface.set_material(WindowMaterial::Vibrancy).unwrap();
        assert_pinned(&panel, true, false);

        surface.set_mode(WindowMode::OverlayNoFocus).unwrap();
        assert_pinned(&panel, false, false);
        assert!(!panel.isKeyWindow());

        surface.set_visible(false);
        assert!(!panel.isVisible());
        surface.set_visible(true);
        assert_pinned(&panel, false, false);

        surface.set_material(WindowMaterial::None).unwrap();
        assert_pinned(&panel, false, false);
        surface.set_material(WindowMaterial::Vibrancy).unwrap();
        assert_pinned(&panel, false, false);

        panel.setLevel(0);
        panel.setCollectionBehavior(NSWindowCollectionBehavior::Default);
        panel.setHidesOnDeactivate(true);
        panel.setCanHide(true);
        surface.reassert_topmost();
        assert_pinned(&panel, false, false);

        surface.set_mode(WindowMode::Normal).unwrap();
        assert_pinned(&panel, true, false);
    }

    fn mouse_clicks_and_keys_work_in_normal_game_and_after_click_through_unlock(
        event_loop: &mut EventLoop<SurfaceEvent>,
        mtm: MainThreadMarker,
    ) {
        let proxy = event_loop.create_proxy();
        let cfg = SurfaceConfig {
            title: "scd-click-test".into(),
            width: 368.0,
            height: 250.0,
            position: Some((140.0, 140.0)),
            mode: WindowMode::Normal,
            material: WindowMaterial::Vibrancy,
            always_on_top: true,
            skip_taskbar: true,
            visible: true,
            ..SurfaceConfig::default()
        };
        let mut surface = SurfaceWindow::new(event_loop, proxy, cfg).expect("surface create");
        let _ = pump(event_loop, 30);
        let panel = find_overlay_panel(mtm);

        let normal_buttons = [
            ("play", Rect::new(80.0, 159.0, 44.0, 36.0)),
            ("prev", Rect::new(44.0, 161.0, 32.0, 32.0)),
            ("next", Rect::new(128.0, 161.0, 32.0, 32.0)),
            ("like", Rect::new(258.0, 205.0, 30.0, 30.0)),
            ("game-toggle", Rect::new(282.0, 10.0, 22.0, 20.0)),
            ("open-main", Rect::new(308.0, 10.0, 22.0, 20.0)),
            ("close", Rect::new(334.0, 10.0, 22.0, 20.0)),
        ];
        let normal_scene = buttons_scene(368.0, 250.0, &normal_buttons);
        for &(id, rect) in &normal_buttons {
            assert_eq!(
                click_rect(event_loop, &panel, &normal_scene, rect),
                vec![LayerId::from(id)],
                "Normal mode click {id}"
            );
        }

        send_key_g(&panel);
        let key_inputs = pump(event_loop, 25);
        assert!(
            key_inputs.iter().any(|inp| matches!(
                inp,
                SurfaceInput::KeyDown {
                    key: KeyCode::Char('g'),
                    ..
                }
            )),
            "Normal mode must deliver keyboard input after click"
        );

        surface.set_mode(WindowMode::OverlayNoFocus).unwrap();
        surface.set_size(332.0, 116.0);
        let _ = pump(event_loop, 20);
        assert!(!panel.isKeyWindow());
        assert!(!panel.canBecomeKeyWindow());

        let compact_buttons = [
            ("play", Rect::new(232.0, 46.0, 30.0, 28.0)),
            ("prev", Rect::new(202.0, 47.0, 26.0, 26.0)),
            ("next", Rect::new(266.0, 47.0, 26.0, 26.0)),
            ("like", Rect::new(296.0, 47.0, 26.0, 26.0)),
            ("click-through-toggle", Rect::new(256.0, 9.0, 20.0, 18.0)),
            ("game-toggle", Rect::new(279.0, 9.0, 20.0, 18.0)),
            ("close", Rect::new(302.0, 9.0, 20.0, 18.0)),
        ];
        let compact_scene = buttons_scene(332.0, 116.0, &compact_buttons);
        for &(id, rect) in &compact_buttons {
            assert_eq!(
                click_rect(event_loop, &panel, &compact_scene, rect),
                vec![LayerId::from(id)],
                "GameCompact click {id}"
            );
            assert!(!panel.isKeyWindow());
        }

        send_key_g(&panel);
        let game_keys = pump(event_loop, 25);
        assert!(
            game_keys
                .iter()
                .all(|inp| !matches!(inp, SurfaceInput::KeyDown { .. })),
            "Game mode must not emit key input"
        );

        surface.set_material(WindowMaterial::None).unwrap();
        assert_eq!(
            click_rect(event_loop, &panel, &compact_scene, compact_buttons[0].1),
            vec![LayerId::from("play")]
        );

        surface.set_click_through(true).unwrap();
        assert!(panel.ignoresMouseEvents());
        send_click(&panel, 247.0, 60.0);
        let blocked = pump(event_loop, 25);
        assert!(blocked.iter().all(|inp| !inp.is_pointer()));

        surface.set_click_through(false).unwrap();
        assert!(!panel.ignoresMouseEvents());
        assert_pinned(&panel, false, false);
        assert_eq!(
            click_rect(event_loop, &panel, &compact_scene, compact_buttons[0].1),
            vec![LayerId::from("play")]
        );

        surface.set_visible(false);
        surface.set_visible(true);
        assert_pinned(&panel, false, false);
        assert_eq!(
            click_rect(event_loop, &panel, &compact_scene, compact_buttons[0].1),
            vec![LayerId::from("play")]
        );

        surface.set_size(368.0, 250.0);
        let _ = pump(event_loop, 20);
        assert_eq!(
            click_rect(event_loop, &panel, &normal_scene, normal_buttons[0].1),
            vec![LayerId::from("play")]
        );
    }
}
