mod assets;
mod body;
mod cli;
mod scene;

use std::path::PathBuf;
use std::time::{Duration, Instant};

use scd_paint::{AccessibilityNode, InteractionState, Palette, Renderer, Scene};
use scd_surface::tao::event::Event;
use scd_surface::tao::event_loop::{ControlFlow, EventLoopBuilder};
use scd_surface::{
    A11yAction, KeyCode, PresentMode, SurfaceConfig, SurfaceEvent, SurfaceInput, SurfaceWindow,
    WindowMaterial, WindowMode, apply_input_to_scene,
};

use crate::assets::{HEIGHT, WIDTH, demo_palette, load_demo_assets};
use crate::cli::{parse_args, print_stats, spawn_exit_timer};
use crate::scene::{DemoState, build_demo_scene};

struct App {
    surface: SurfaceWindow,
    renderer: Renderer,
    palette: Palette,
    scene: Scene,
    interaction: InteractionState,
    last_a11y: Vec<AccessibilityNode>,
    demo: DemoState,
    dump_path: PathBuf,
    start: Instant,
    frame_times_ms: Vec<f64>,
}

impl App {
    fn draw(&mut self, now: Duration) {
        let t0 = Instant::now();
        match self
            .renderer
            .render(&self.scene, &self.palette, now, &self.interaction)
        {
            Ok(report) => {
                if report.changed {
                    let _ = self.surface.present_renderer(&self.renderer, report.damage);
                    self.frame_times_ms
                        .push(t0.elapsed().as_secs_f64() * 1000.0);
                    let a11y = self.scene.accessibility_list(now, &self.interaction);
                    if a11y != self.last_a11y {
                        self.surface.update_accessibility(&a11y);
                        self.last_a11y = a11y;
                    }
                }
                let next_at = report.next_deadline.map(|d| self.start + d);
                self.surface.set_frame_pacing(next_at, self.scene.max_fps);
            }
            Err(err) => {
                eprintln!("render error: {err}");
                self.surface.set_frame_pacing(None, None);
            }
        }
    }

    fn dump_png(&mut self) {
        if let Ok(png) = self.renderer.encode_png() {
            let _ = std::fs::write(&self.dump_path, png);
            self.demo.last_action = "dumped png".into();
            println!("DUMPED {}", self.dump_path.display());
        }
    }

    fn apply_action(&mut self, action: &str) {
        match action {
            "btn-normal" => {
                let _ = self.surface.set_mode(WindowMode::Normal);
                self.demo.mode = self.surface.mode();
                self.demo.last_action = "normal".into();
            }
            "btn-overlay" => match self.surface.set_mode(WindowMode::OverlayNoFocus) {
                Ok(()) => {
                    self.demo.mode = self.surface.mode();
                    self.demo.last_action = "overlay".into();
                }
                Err(e) => self.demo.last_action = format!("err: {e}"),
            },
            "btn-ct" => {
                let next = !self.demo.click_through;
                let _ = self.surface.set_click_through(next);
                self.demo.click_through = self.surface.click_through();
                self.demo.last_action = format!("ct={next}");
            }
            "btn-anim" => {
                self.demo.animating = !self.demo.animating;
                self.demo.last_action = if self.demo.animating {
                    "anim on"
                } else {
                    "anim off"
                }
                .into();
            }
            "btn-dump" => self.dump_png(),
            other => self.demo.last_action = format!("clicked {other}"),
        }
    }

    fn handle_input(&mut self, input: SurfaceInput) -> bool {
        let now = self.start.elapsed();
        let mut rebuild = false;
        match &input {
            SurfaceInput::CloseRequested => return true,
            SurfaceInput::ScaleChanged { .. } => rebuild = true,
            SurfaceInput::KeyDown { key, .. } => match key {
                KeyCode::Escape | KeyCode::Char('q') => return true,
                KeyCode::Char('1') => self.apply_action("btn-normal"),
                KeyCode::Char('2') => self.apply_action("btn-overlay"),
                KeyCode::Char('3') => self.apply_action("btn-ct"),
                KeyCode::Char('a') => self.apply_action("btn-anim"),
                KeyCode::Char('v') => {
                    let next = if self.demo.material == WindowMaterial::None {
                        WindowMaterial::Auto
                    } else {
                        WindowMaterial::None
                    };
                    let _ = self.surface.set_material(next);
                    self.demo.material = self.surface.material();
                    self.demo.last_action = format!("mat={next:?}");
                }
                KeyCode::Char('p') => self.dump_png(),
                _ => return false,
            },
            _ => {}
        }
        if matches!(input, SurfaceInput::KeyDown { .. }) {
            rebuild = true;
        }

        let out = apply_input_to_scene(&self.scene, now, &mut self.interaction, &input);
        if let Some(clicked) = out.clicked {
            self.demo.clicks += 1;
            self.apply_action(clicked.as_str());
            println!(
                "CLICK target={} total={}",
                clicked.as_str(),
                self.demo.clicks
            );
            rebuild = true;
        }
        if rebuild {
            self.scene = build_demo_scene(self.surface.scale_factor() as f32, &self.demo);
        }
        if rebuild || out.state_changed {
            self.draw(now);
        }
        false
    }

    fn print_stats(&self, initial_renders: u64) {
        let total = self.renderer.render_count();
        let post_init = total.saturating_sub(initial_renders);
        let skip_init = if self.frame_times_ms.len() > 1 { 1 } else { 0 };
        print_stats(
            self.start.elapsed().as_secs_f64(),
            total,
            post_init,
            self.demo.clicks,
            &self.frame_times_ms[skip_init..],
            self.surface.present_stats(),
            self.surface.frame_callback_count(),
        );
    }
}

fn main() {
    let cli = parse_args();
    #[allow(unused_mut)]
    let mut event_loop = EventLoopBuilder::<SurfaceEvent>::with_user_event().build();
    #[cfg(target_os = "macos")]
    if cli.mode == WindowMode::OverlayNoFocus {
        use scd_surface::tao::platform::macos::{ActivationPolicy, EventLoopExtMacOS};
        event_loop.set_activation_policy(ActivationPolicy::Accessory);
        event_loop.set_activate_ignoring_other_apps(false);
    }
    let proxy = event_loop.create_proxy();
    let exit_proxy = proxy.clone();
    let config = SurfaceConfig {
        title: "SoundCloud Native Paint Demo".to_string(),
        width: f64::from(WIDTH),
        height: f64::from(HEIGHT),
        position: cli.position,
        mode: cli.mode,
        material: if cli.vibrancy {
            WindowMaterial::Auto
        } else {
            WindowMaterial::None
        },
        present_mode: if cli.compatibility {
            PresentMode::Compatibility
        } else {
            PresentMode::Auto
        },
        click_through: cli.click_through,
        always_on_top: false,
        skip_taskbar: cli.mode == WindowMode::OverlayNoFocus,
        resizable: false,
        visible: true,
        dark: true,
        corner_radius: 18.0,
    };

    let surface = SurfaceWindow::new(&event_loop, proxy, config).expect("surface create");
    let mut renderer = Renderer::new();
    load_demo_assets(&mut renderer);
    let demo = DemoState {
        mode: surface.mode(),
        click_through: surface.click_through(),
        animating: cli.animate,
        max_fps: cli.max_fps,
        material: surface.material(),
        clicks: 0,
        last_action: "ready".to_string(),
    };
    let scene = build_demo_scene(surface.scale_factor() as f32, &demo);
    let start = Instant::now();
    if let Some(dur) = cli.exit_after {
        spawn_exit_timer(dur, exit_proxy);
    }
    let mut app = App {
        surface,
        renderer,
        palette: demo_palette(),
        scene,
        interaction: InteractionState::default(),
        last_a11y: Vec::new(),
        demo,
        dump_path: cli.dump_path,
        start,
        frame_times_ms: Vec::new(),
    };

    let caps = app.surface.capabilities();
    println!(
        "DEMO_READY pid={} backend={} pacer={} on_top_no_focus={} mode={:?} click_through={} animate={}",
        std::process::id(),
        caps.backend,
        caps.pacer,
        caps.on_top_no_focus,
        app.demo.mode,
        app.demo.click_through,
        app.demo.animating
    );

    app.draw(Duration::ZERO);
    let initial_renders = app.renderer.render_count();
    if cli.dump_and_exit {
        app.dump_png();
    }

    let mut printed_stats = false;
    event_loop.run(move |event, _, control_flow| {
        if cli.dump_and_exit || printed_stats {
            *control_flow = ControlFlow::Exit;
            return;
        }
        let mut exit_now = false;
        match event {
            Event::WindowEvent { event: win_ev, .. } => {
                if let Some(input) = app.surface.translate_window_event(&win_ev) {
                    exit_now = app.handle_input(input);
                }
            }
            Event::UserEvent(SurfaceEvent::Input(input)) => {
                exit_now = app.handle_input(input);
            }
            Event::UserEvent(SurfaceEvent::A11y(A11yAction::Click(id))) => {
                app.demo.clicks += 1;
                app.apply_action(id.as_str());
                app.scene = build_demo_scene(app.surface.scale_factor() as f32, &app.demo);
                app.draw(app.start.elapsed());
            }
            Event::UserEvent(SurfaceEvent::FrameTick) if app.surface.poll_frame_tick() => {
                app.draw(app.start.elapsed());
            }
            _ => {}
        }

        if exit_now {
            if !printed_stats {
                printed_stats = true;
                app.surface.set_frame_pacing(None, None);
                app.print_stats(initial_renders);
            }
            *control_flow = ControlFlow::Exit;
            return;
        }

        *control_flow = ControlFlow::Wait;
    });
}
