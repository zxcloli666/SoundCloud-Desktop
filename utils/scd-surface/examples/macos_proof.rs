#[cfg(not(target_os = "macos"))]
fn main() {
    println!("macos_proof is macOS-only");
}

#[cfg(target_os = "macos")]
fn main() {
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};

    use objc2_app_kit::{
        NSApplication, NSEvent, NSEventModifierFlags, NSEventType, NSFloatingWindowLevel, NSWindow,
        NSWorkspace,
    };
    use objc2_core_foundation::CGPoint;
    use objc2_foundation::MainThreadMarker;
    use scd_paint::{
        AccessibilityInfo, AccessibilityRole, Color, InteractionState, Layer, LayerId, LayerKind,
        Paint, Palette, Rect, Renderer, Scene,
    };
    use scd_surface::tao::event::{Event, StartCause};
    use scd_surface::tao::event_loop::{ControlFlow, EventLoopBuilder};
    use scd_surface::tao::platform::macos::{ActivationPolicy, EventLoopExtMacOS};
    use scd_surface::tao::platform::run_return::EventLoopExtRunReturn;
    use scd_surface::{
        SurfaceConfig, SurfaceEvent, SurfaceWindow, WindowMode, apply_input_to_scene,
    };

    let frontmost = || -> (String, i32) {
        let ws = NSWorkspace::sharedWorkspace();
        ws.frontmostApplication()
            .map(|a| {
                let name = a
                    .localizedName()
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| "unknown".into());
                let pid: i32 = unsafe { objc2::msg_send![&*a, processIdentifier] };
                (name, pid)
            })
            .unwrap_or_else(|| ("none".into(), -1))
    };

    let (before_name, before_pid) = frontmost();
    let my_pid = std::process::id() as i32;
    let mtm = MainThreadMarker::new().expect("main thread");
    let mut event_loop = EventLoopBuilder::<SurfaceEvent>::with_user_event().build();
    event_loop.set_activation_policy(ActivationPolicy::Accessory);
    event_loop.set_activate_ignoring_other_apps(false);
    let proxy = event_loop.create_proxy();

    let top_cfg = SurfaceConfig {
        title: "scd-proof-top".into(),
        width: 240.0,
        height: 120.0,
        position: Some((200.0, 200.0)),
        mode: WindowMode::OverlayNoFocus,
        click_through: false,
        skip_taskbar: true,
        visible: true,
        ..SurfaceConfig::default()
    };
    let mut top = SurfaceWindow::new(&event_loop, proxy.clone(), top_cfg).unwrap();

    let mut scene = Scene::new(240.0, 120.0, top.scale_factor() as f32);
    scene.layers.push(
        Layer::new(
            "hit-btn",
            LayerKind::Rect {
                rect: Rect::new(0.0, 0.0, 240.0, 120.0),
                fill: Paint::solid(Color::rgba(255, 85, 0, 230)),
                border: None,
            },
        )
        .with_interactive(AccessibilityInfo::new(AccessibilityRole::Button, "Hit")),
    );
    let mut renderer = Renderer::without_system_fonts();
    let palette = Palette::default();
    let idle = InteractionState::default();
    renderer
        .render(&scene, &palette, Duration::ZERO, &idle)
        .unwrap();
    top.present_renderer(&renderer, None).unwrap();

    let flush_until = Instant::now() + Duration::from_millis(150);
    event_loop.run_return(|_, _, control_flow| {
        if Instant::now() >= flush_until {
            *control_flow = ControlFlow::Exit;
        } else {
            *control_flow = ControlFlow::WaitUntil(flush_until);
        }
    });

    let ns_app = NSApplication::sharedApplication(mtm);
    let overlay_win = ns_app
        .windows()
        .into_iter()
        .find(|w| w.level() == NSFloatingWindowLevel && w.isVisible())
        .expect("overlay NSPanel at NSFloatingWindowLevel");

    assert!(!overlay_win.canBecomeKeyWindow());
    assert!(!overlay_win.canBecomeMainWindow());
    assert!(!overlay_win.isKeyWindow());
    assert!(!overlay_win.ignoresMouseEvents());
    assert_eq!(overlay_win.level(), NSFloatingWindowLevel);

    let frame = overlay_win.frame();
    let screen_mid = CGPoint::new(
        frame.origin.x + frame.size.width * 0.5,
        frame.origin.y + frame.size.height * 0.5,
    );
    let overlay_num = overlay_win.windowNumber();
    let local_pt = CGPoint::new(frame.size.width * 0.5, frame.size.height * 0.5);
    let down = NSEvent::mouseEventWithType_location_modifierFlags_timestamp_windowNumber_context_eventNumber_clickCount_pressure(
        NSEventType::LeftMouseDown,
        local_pt,
        NSEventModifierFlags::empty(),
        0.0,
        overlay_num,
        None,
        1,
        1,
        1.0,
    )
    .expect("mouse down");
    let up = NSEvent::mouseEventWithType_location_modifierFlags_timestamp_windowNumber_context_eventNumber_clickCount_pressure(
        NSEventType::LeftMouseUp,
        local_pt,
        NSEventModifierFlags::empty(),
        0.01,
        overlay_num,
        None,
        2,
        1,
        0.0,
    )
    .expect("mouse up");
    overlay_win.sendEvent(&down);
    overlay_win.sendEvent(&up);

    let clicked = Arc::new(Mutex::new(Vec::<LayerId>::new()));
    let clicked_cb = Arc::clone(&clicked);
    let mut state = InteractionState::default();
    let stop_at = Instant::now() + Duration::from_millis(120);
    event_loop.run_return(|event, _, control_flow| {
        *control_flow = ControlFlow::WaitUntil(stop_at);
        match event {
            Event::UserEvent(SurfaceEvent::Input(inp)) => {
                let out = apply_input_to_scene(&scene, Duration::ZERO, &mut state, &inp);
                if let Some(id) = out.clicked {
                    clicked_cb.lock().unwrap().push(id);
                }
            }
            Event::NewEvents(StartCause::ResumeTimeReached { .. }) | Event::MainEventsCleared
                if Instant::now() >= stop_at =>
            {
                *control_flow = ControlFlow::Exit;
            }
            _ => {}
        }
    });

    let (after_name, after_pid) = frontmost();
    println!(
        "FOCUS_PROOF my_pid={my_pid} before={before_name}({before_pid}) after={after_name}({after_pid}) overlay_key={} clicked={:?}",
        overlay_win.isKeyWindow(),
        clicked.lock().unwrap()
    );
    assert_eq!(
        clicked.lock().unwrap().as_slice(),
        &[LayerId::from("hit-btn")]
    );
    assert!(!overlay_win.isKeyWindow());
    assert_eq!(after_pid, before_pid);
    assert_ne!(after_pid, my_pid);

    let bottom_cfg = SurfaceConfig {
        title: "scd-proof-bottom".into(),
        width: 240.0,
        height: 120.0,
        position: Some((200.0, 200.0)),
        mode: WindowMode::Normal,
        visible: true,
        ..SurfaceConfig::default()
    };
    let mut bottom = SurfaceWindow::new(&event_loop, proxy, bottom_cfg).unwrap();
    bottom.present_renderer(&renderer, None).unwrap();
    let bottom_win = ns_app
        .windows()
        .into_iter()
        .find(|w| w.level() == 0 && w.isVisible())
        .expect("bottom normal NSWindow");

    let find_window =
        |mtm: MainThreadMarker, pt: CGPoint, target: isize, fallback: isize| -> (isize, isize) {
            let mut blocker = 0isize;
            let mut hit = NSWindow::windowNumberAtPoint_belowWindowWithWindowNumber(pt, 0, mtm);
            for _ in 0..32 {
                if hit == target || hit == fallback || hit == 0 {
                    break;
                }
                blocker = hit;
                hit = NSWindow::windowNumberAtPoint_belowWindowWithWindowNumber(pt, blocker, mtm);
            }
            (blocker, hit)
        };

    let wait_hit = |event_loop: &mut scd_surface::tao::event_loop::EventLoop<SurfaceEvent>,
                    want: isize,
                    other: isize|
     -> (isize, isize) {
        let deadline = Instant::now() + Duration::from_secs(2);
        let mut last = (0isize, 0isize);
        while Instant::now() < deadline {
            last = find_window(mtm, screen_mid, want, other);
            if last.1 == want {
                break;
            }
            let step = Instant::now() + Duration::from_millis(50);
            event_loop.run_return(|_, _, cf| {
                *cf = if Instant::now() >= step {
                    ControlFlow::Exit
                } else {
                    ControlFlow::WaitUntil(step)
                };
            });
        }
        last
    };

    let bottom_num = bottom_win.windowNumber();
    let (blocker, hit_solid) = wait_hit(&mut event_loop, overlay_num, bottom_num);
    println!(
        "WINDOWSERVER_SOLID blocker={blocker} overlay={overlay_num} bottom={bottom_num} hit={hit_solid}"
    );
    assert_eq!(hit_solid, overlay_num);

    top.set_click_through(true).unwrap();
    assert!(overlay_win.ignoresMouseEvents());
    let (b_ct, hit_ct) = wait_hit(&mut event_loop, bottom_num, overlay_num);
    println!(
        "WINDOWSERVER_CLICKTHROUGH blocker={b_ct} overlay={overlay_num} bottom={bottom_num} hit={hit_ct}"
    );
    assert_ne!(hit_ct, overlay_num);
    assert_eq!(hit_ct, bottom_num);

    top.set_click_through(false).unwrap();
    assert!(!overlay_win.ignoresMouseEvents());
    let (b_rs, hit_restored) = wait_hit(&mut event_loop, overlay_num, bottom_num);
    println!("WINDOWSERVER_RESTORED blocker={b_rs} overlay={overlay_num} hit={hit_restored}");
    assert_eq!(hit_restored, overlay_num);
    println!("MACOS_PROOF_OK");
}
